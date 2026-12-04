import ctypes
import sys
from ctypes import wintypes
from pathlib import Path

WM_SETICON = 0x0080
WM_GETICON = 0x007F
ICON_SMALL = 0
ICON_BIG = 1
GCLP_HICON = -14
IMAGE_ICON = 1
LR_LOADFROMFILE = 0x0010
TASKBAR_ICON_SIZE = 256

_transparent_hicon = None
_taskbar_hicon = None


def _configure_user32(user32) -> None:
    user32.SendMessageW.restype = ctypes.c_void_p
    user32.SendMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user32.SetClassLongPtrW.restype = ctypes.c_void_p
    user32.SetClassLongPtrW.argtypes = [wintypes.HWND, ctypes.c_int, ctypes.c_void_p]
    user32.CreateIcon.restype = ctypes.c_void_p
    user32.LoadImageW.restype = ctypes.c_void_p
    user32.LoadImageW.argtypes = [
        wintypes.HINSTANCE,
        wintypes.LPCWSTR,
        wintypes.UINT,
        ctypes.c_int,
        ctypes.c_int,
        wintypes.UINT,
    ]


def _resolve_ico_path() -> Path | None:
    base_dirs = []
    if getattr(sys, "frozen", False) and hasattr(sys, "_MEIPASS"):
        base_dirs.append(Path(sys._MEIPASS))
    base_dirs.append(Path(__file__).resolve().parents[2])
    for root in base_dirs:
        candidate = root / "assets" / "orbit.ico"
        if candidate.is_file():
            return candidate
    return None


def _get_taskbar_hicon(hwnd: int, user32) -> int:
    global _taskbar_hicon
    if _taskbar_hicon:
        return _taskbar_hicon

    try:
        from .icons import render_logo_image

        hicon = int(render_logo_image(TASKBAR_ICON_SIZE).toHICON())
        if hicon:
            _taskbar_hicon = hicon
            return _taskbar_hicon
    except Exception:
        pass

    ico_path = _resolve_ico_path()
    if ico_path is not None:
        hicon = user32.LoadImageW(
            None,
            str(ico_path),
            IMAGE_ICON,
            TASKBAR_ICON_SIZE,
            TASKBAR_ICON_SIZE,
            LR_LOADFROMFILE,
        )
        if hicon:
            _taskbar_hicon = int(hicon)
            return _taskbar_hicon

    fallback = user32.SendMessageW(hwnd, WM_GETICON, ICON_BIG, 0)
    if not fallback:
        raise OSError(f"Could not retrieve the window icon for hwnd {hwnd}")
    return int(fallback)


def hide_titlebar_icon(hwnd: int) -> None:
    if sys.platform != "win32":
        return

    global _transparent_hicon
    user32 = ctypes.windll.user32
    _configure_user32(user32)

    if _transparent_hicon is None:
        and_mask = (ctypes.c_byte * 32)()
        ctypes.memset(and_mask, 0xFF, 32)
        xor_mask = (ctypes.c_byte * 32)()
        ctypes.memset(xor_mask, 0x00, 32)
        _transparent_hicon = user32.CreateIcon(None, 16, 16, 1, 1, and_mask, xor_mask)
    user32.SendMessageW(hwnd, WM_SETICON, ICON_SMALL, _transparent_hicon)


def set_taskbar_icon(hwnd: int) -> None:
    if sys.platform != "win32":
        return

    user32 = ctypes.windll.user32
    _configure_user32(user32)

    taskbar_hicon = _get_taskbar_hicon(hwnd, user32)
    user32.SendMessageW(hwnd, WM_SETICON, ICON_BIG, taskbar_hicon)
    user32.SetClassLongPtrW(hwnd, GCLP_HICON, taskbar_hicon)
