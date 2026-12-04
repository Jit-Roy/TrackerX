# -*- mode: python ; coding: utf-8 -*-

import os
import sys
from collections import deque
from pathlib import Path

import pefile


def _env_binary_dirs() -> list[Path]:
    """Return existing DLL directories belonging to the active Python environment."""
    candidates: list[Path] = []
    for prefix in (sys.prefix, getattr(sys, "base_prefix", sys.prefix)):
        if not prefix:
            continue
        root = Path(prefix).resolve()
        candidates.extend([
            root,
            root / "DLLs",
            root / "Library" / "bin",
            root / "Library" / "usr" / "bin",
        ])

    seen: set[Path] = set()
    unique: list[Path] = []
    for directory in candidates:
        if directory.is_dir() and directory not in seen:
            seen.add(directory)
            unique.append(directory)
    return unique


def _windows_system_dirs() -> list[Path]:
    sys_root = Path(os.environ.get("SystemRoot", r"C:\Windows")).resolve()
    dirs = [
        sys_root / "System32",
        sys_root,
        sys_root / "System32" / "Wbem",
        sys_root / "System32" / "WindowsPowerShell" / "v1.0",
    ]
    return [d for d in dirs if d.is_dir()]


def _isolate_build_path() -> None:
    """Restrict PATH during PyInstaller analysis to the active Python env + Windows system dirs.

    Prevents external toolchains on PATH (such as a base Anaconda install, MinGW, or CUDA)
    from leaking incompatible DLLs (e.g. non-inbox icuuc.dll) into the bundle.
    """
    if sys.platform != "win32":
        return

    env_dirs = _env_binary_dirs()
    for d in env_dirs:
        if hasattr(os, "add_dll_directory"):
            try:
                os.add_dll_directory(str(d))
            except OSError:
                pass

    clean_path = [str(d) for d in env_dirs + _windows_system_dirs()]
    os.environ["PATH"] = os.pathsep.join(clean_path)


_isolate_build_path()


def _parse_pe_info(path: Path, cache: dict[Path, dict]) -> dict | None:
    resolved = path.resolve()
    if resolved in cache:
        return cache[resolved]

    suffix = resolved.suffix.lower()
    if suffix not in (".dll", ".pyd", ".exe") or not resolved.is_file():
        cache[resolved] = None
        return None

    try:
        pe = pefile.PE(str(resolved), fast_load=True)
        pe.max_symbol_exports = 65536
        pe.parse_data_directories(
            directories=[
                pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_EXPORT"],
                pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_IMPORT"],
                pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_RESOURCE"],
            ]
        )
    except Exception:
        cache[resolved] = None
        return None

    imports: dict[str, set[str]] = {}
    for entry in getattr(pe, "DIRECTORY_ENTRY_IMPORT", []) or []:
        dll_name = entry.dll.decode("utf-8", errors="ignore").lower()
        syms = imports.setdefault(dll_name, set())
        for sym in entry.imports:
            if sym.name:
                syms.add(sym.name.decode("utf-8", errors="ignore"))

    exports: set[str] = set()
    export_dir = getattr(pe, "DIRECTORY_ENTRY_EXPORT", None)
    if export_dir is not None:
        for sym in export_dir.symbols:
            if sym.name:
                exports.add(sym.name.decode("utf-8", errors="ignore"))

    version = (0, 0, 0, 0)
    vs_info = getattr(pe, "VS_FIXEDFILEINFO", None)
    if vs_info:
        v = vs_info[0]
        version = (
            v.FileVersionMS >> 16,
            v.FileVersionMS & 0xFFFF,
            v.FileVersionLS >> 16,
            v.FileVersionLS & 0xFFFF,
        )

    pe.close()
    info = {"imports": imports, "exports": exports, "version": version}
    cache[resolved] = info
    return info


def _is_system_api_set(dll_lower: str) -> bool:
    return dll_lower.startswith(("api-ms-win-", "ext-ms-win-"))


def _resolve_universal_binaries(entries: list[tuple[str, str, str]]) -> list[tuple[str, str, str]]:
    """Validate and resolve PE binary dependencies inside the active Python environment."""
    if sys.platform != "win32":
        return entries

    env_dirs = _env_binary_dirs()
    spec_root = Path(SPECPATH).resolve()
    trusted_roots = {
        *(Path(p).resolve() for p in (sys.prefix, getattr(sys, "base_prefix", sys.prefix)) if p),
        spec_root,
    }
    sys32 = Path(os.environ.get("SystemRoot", r"C:\Windows")).resolve() / "System32"
    pe_cache: dict[Path, dict] = {}

    def is_trusted_source(src: Path) -> bool:
        try:
            r = src.resolve()
        except OSError:
            return False
        return any(r == root or root in r.parents for root in trusted_roots)

    def find_in_dirs(dll_lower: str, search_dirs: list[Path]) -> Path | None:
        for d in search_dirs:
            if not d.is_dir():
                continue
            direct = d / dll_lower
            if direct.is_file():
                return direct
            try:
                for child in d.iterdir():
                    if child.name.lower() == dll_lower and child.is_file():
                        return child
            except OSError:
                continue
        return None

    # Gather package subdirs already represented in the bundle (e.g. PySide6, shiboken6).
    pkg_src_dirs: list[Path] = []
    seen_pkg_dirs: set[Path] = set()
    for _, src, _ in entries:
        p = Path(src).resolve().parent
        if p not in seen_pkg_dirs and is_trusted_source(p):
            seen_pkg_dirs.add(p)
            pkg_src_dirs.append(p)

    search_dirs = env_dirs + [d for d in pkg_src_dirs if d not in env_dirs]

    # Step 1: Reject or re-point binaries picked from outside the active environment.
    cleaned: list[tuple[str, str, str]] = []
    for dest, src, kind in entries:
        src_path = Path(src)
        if kind == "BINARY" and not is_trusted_source(src_path):
            dll_lower = src_path.name.lower()
            replacement = find_in_dirs(dll_lower, search_dirs)
            if replacement is not None:
                cleaned.append((dest, str(replacement), kind))
            elif (sys32 / src_path.name).is_file():
                print(f"[DLL Resolver] Dropping external system-shadowing DLL: {src}")
            else:
                cleaned.append((dest, src, kind))
        else:
            cleaned.append((dest, src, kind))

    # Index current binaries by normalized dest and by lowercase basename.
    by_dest: dict[str, tuple[str, str, str]] = {}
    for dest, src, kind in cleaned:
        norm_dest = dest.replace("/", "\\")
        key = norm_dest.lower()
        if key not in by_dest:
            by_dest[key] = (norm_dest, src, kind)

    def index_by_name() -> dict[str, list[tuple[str, Path]]]:
        mapping: dict[str, list[tuple[str, Path]]] = {}
        for dest, src, kind in by_dest.values():
            if kind == "BINARY":
                mapping.setdefault(Path(dest).name.lower(), []).append((dest, Path(src)))
        return mapping

    # Step 2: Recursively resolve missing non-system DLL dependencies.
    queue = deque(by_dest.values())
    scanned: set[str] = set()
    while queue:
        dest, src, kind = queue.popleft()
        dest_key = dest.lower()
        if kind != "BINARY" or dest_key in scanned:
            continue
        scanned.add(dest_key)

        src_path = Path(src)
        pe_info = _parse_pe_info(src_path, pe_cache)
        if not pe_info:
            continue

        by_name = index_by_name()
        caller_dir = Path(dest).parent
        local_search = [src_path.parent] + [d for d in search_dirs if d != src_path.parent]

        for imp_dll_lower, req_syms in pe_info["imports"].items():
            if _is_system_api_set(imp_dll_lower):
                continue
            if imp_dll_lower in by_name:
                continue

            sys_candidate = find_in_dirs(imp_dll_lower, [sys32])
            if sys_candidate is not None:
                sys_info = _parse_pe_info(sys_candidate, pe_cache)
                if sys_info and req_syms.issubset(sys_info["exports"]):
                    continue

            resolved = find_in_dirs(imp_dll_lower, local_search)
            if resolved is not None:
                target_dest = (
                    resolved.name
                    if str(caller_dir) in (".", "")
                    else f"{caller_dir}\\{resolved.name}"
                )
                # Prefer root "." for shared conda/env Library/bin DLLs so all modules see them.
                if resolved.parent in env_dirs:
                    target_dest = resolved.name
                entry = (target_dest, str(resolved), "BINARY")
                key = target_dest.lower()
                if key not in by_dest:
                    by_dest[key] = entry
                    queue.append(entry)
                    print(f"[DLL Resolver] Added missing dependency: {target_dest} <- {resolved}")

    # Step 3: Remove bundled DLLs that fail caller export checks when System32 provides a valid one.
    by_name = index_by_name()
    to_remove_keys: set[str] = set()
    for dest, src, kind in list(by_dest.values()):
        if kind != "BINARY":
            continue
        pe_info = _parse_pe_info(Path(src), pe_cache)
        if not pe_info:
            continue

        caller_dir_str = str(Path(dest).parent).lower()
        for imp_dll_lower, req_syms in pe_info["imports"].items():
            if not req_syms or _is_system_api_set(imp_dll_lower):
                continue
            candidates = by_name.get(imp_dll_lower, [])
            if not candidates:
                continue

            sys_candidate = find_in_dirs(imp_dll_lower, [sys32])
            sys_info = _parse_pe_info(sys_candidate, pe_cache) if sys_candidate else None
            sys_valid = bool(sys_info and req_syms.issubset(sys_info["exports"]))

            # Check in Windows lookup order: caller's directory, then bundle root.
            ordered = sorted(
                candidates,
                key=lambda item: (
                    0 if str(Path(item[0]).parent).lower() == caller_dir_str else 1,
                    0 if str(Path(item[0]).parent) in (".", "") else 1,
                ),
            )
            for cand_dest, cand_src in ordered:
                cand_info = _parse_pe_info(cand_src, pe_cache)
                if cand_info and not req_syms.issubset(cand_info["exports"]) and sys_valid:
                    print(
                        f"[DLL Resolver] Dropping incompatible DLL {cand_dest} "
                        f"(missing exports for {dest}; System32 provides them)"
                    )
                    to_remove_keys.add(cand_dest.lower())

    for k in to_remove_keys:
        by_dest.pop(k, None)

    # Prune orphan dependencies brought in exclusively by dropped DLLs (e.g. icudt*.dll).
    if to_remove_keys:
        reachable_names: set[str] = set()
        for dest, src, kind in by_dest.values():
            if kind != "BINARY":
                continue
            pe_info = _parse_pe_info(Path(src), pe_cache)
            if pe_info:
                reachable_names.update(pe_info["imports"].keys())
        for removed_key in to_remove_keys:
            # Remove any icudt*.dll not imported by remaining binaries.
            for dest_key, (_, _, kind) in list(by_dest.items()):
                name = Path(dest_key).name.lower()
                if kind == "BINARY" and name.startswith("icudt") and name not in reachable_names:
                    print(f"[DLL Resolver] Pruning orphaned ICU data DLL: {dest_key}")
                    by_dest.pop(dest_key, None)

    # Step 4: Harmonize duplicate VC++ runtime DLLs so bundle root never preloads an older version.
    runtime_prefixes = ("msvcp140", "vcruntime140")
    by_name = index_by_name()
    for dll_lower, candidates in by_name.items():
        if not dll_lower.startswith(runtime_prefixes) or len(candidates) < 2:
            continue
        best_src = None
        best_ver = (0, 0, 0, 0)
        for _, cand_src in candidates:
            info = _parse_pe_info(cand_src, pe_cache)
            ver = info["version"] if info else (0, 0, 0, 0)
            if ver > best_ver:
                best_ver = ver
                best_src = cand_src
        if best_src is not None:
            for cand_dest, cand_src in candidates:
                key = cand_dest.lower()
                if key in by_dest and cand_src != best_src:
                    by_dest[key] = (by_dest[key][0], str(best_src), "BINARY")
                    print(
                        f"[DLL Resolver] Harmonized {cand_dest} -> {best_src} "
                        f"(v{'.'.join(map(str, best_ver))})"
                    )

    return list(by_dest.values())


a = Analysis(
    ['main.py'],
    pathex=[],
    binaries=[],
    datas=[('assets', 'assets')],
    hiddenimports=[],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[],
    noarchive=False,
    optimize=0,
)
a.binaries = _resolve_universal_binaries(a.binaries)
pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    [],
    exclude_binaries=True,
    name='TrackerX',
    icon='assets/orbit.ico',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    console=False,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
)
coll = COLLECT(
    exe,
    a.binaries,
    a.datas,
    strip=False,
    upx=True,
    upx_exclude=[],
    name='TrackerX',
)
