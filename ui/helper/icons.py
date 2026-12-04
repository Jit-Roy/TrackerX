from __future__ import annotations

from PySide6.QtCore import Qt, QRectF
from PySide6.QtGui import QIcon, QImage, QPainter, QPixmap
from PySide6.QtSvg import QSvgRenderer

ORBIT_LOGO_SVG = b"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="84 95 344 344" role="img">
  <title>Week ring: seven day segments, today highlighted</title>
  <path d="M268.3 106.5A150 150 0 0 1 365.2 153.2L327.3 188.8A98 98 0 0 0 264.1 158.3Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M380.6 172.4A150 150 0 0 1 404.5 277.2L353.0 269.9A98 98 0 0 0 337.4 201.4Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M399.0 301.3A150 150 0 0 1 332.0 385.3L305.6 340.5A98 98 0 0 0 349.4 285.6Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M317.6 416.6A172 172 0 0 1 194.4 416.6L223.0 341.9A92 92 0 0 0 289.0 341.9Z" fill="#D62839" stroke="#D62839" stroke-width="14" stroke-linejoin="round"/>
  <path d="M180.0 385.3A150 150 0 0 1 113.0 301.3L162.6 285.6A98 98 0 0 0 206.4 340.5Z" fill="#FFC933" stroke="#D62839" stroke-width="12" stroke-linejoin="round"/>
  <path d="M107.5 277.2A150 150 0 0 1 131.4 172.4L174.6 201.4A98 98 0 0 0 159.0 269.9Z" fill="#FFC933" stroke="#D62839" stroke-width="12" stroke-linejoin="round"/>
  <path d="M146.8 153.2A150 150 0 0 1 243.7 106.5L247.9 158.3A98 98 0 0 0 184.7 188.8Z" fill="#FFC933" stroke="#D62839" stroke-width="12" stroke-linejoin="round"/>
  <path d="M256 256L256.0 312.0" stroke="#D62839" stroke-width="16" stroke-linecap="round"/>
  <circle cx="256" cy="256" r="20" fill="#D62839"/>
</svg>"""

APP_LOGO_SVG = ORBIT_LOGO_SVG

# Include 100%, 125%, 150%, 175%, 200%, 250%, and 300% Windows DPI taskbar/shell sizes.
_ICON_SIZES = (16, 20, 24, 30, 32, 36, 40, 48, 60, 64, 72, 80, 96, 128, 256)


def render_logo_image(size: int = 256) -> QImage:
    """Render the application logo SVG to a transparent ARGB32_Premultiplied QImage."""
    image = QImage(size, size, QImage.Format.Format_ARGB32_Premultiplied)
    image.fill(Qt.GlobalColor.transparent)
    renderer = QSvgRenderer(APP_LOGO_SVG)
    painter = QPainter(image)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.setRenderHint(QPainter.RenderHint.SmoothPixmapTransform)
    renderer.render(painter, QRectF(0, 0, size, size))
    painter.end()
    return image


def build_orbit_icon(size: int = 256) -> QIcon:
    """Build a multi-resolution QIcon covering all standard and HiDPI Windows sizes."""
    icon = QIcon()
    sizes = list(_ICON_SIZES)
    if size > 0 and size not in sizes:
        sizes.append(size)
        sizes.sort()
    for s in sizes:
        icon.addPixmap(QPixmap.fromImage(render_logo_image(s)))
    return icon


build_app_icon = build_orbit_icon
