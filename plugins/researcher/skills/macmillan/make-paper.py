#!/usr/bin/env python3
"""Generate the paper ground and the impression overlay for clifford.sty.

Colours are MEASURED from the UCLA facsimile of Clifford, *Elements of
Dynamic*, Macmillan 1878, scan page 14 rendered at 300 dpi:

    paper          RGB 249.4 239.3 200.3   #f9efc8   sd 2.1 per channel
    ink (darkest)  RGB  56.2  45.2  41.5   #382d29   sd 6.0 per channel
    ink coverage   11.17 per cent of the page below half luminance

The ink is a warm brown-black, not neutral black, and the paper is a warm
cream. Both are used as measured rather than chosen.

Two images are produced for the crown octavo sheet, 5 x 7.5 in, which is the
package's only trim:

    paper-ground.jpg     laid behind every page: the cream, a low-frequency
                         mottle, a fine wove grain, edge darkening from age,
                         and sparse foxing specks. No alpha, so JPEG.
    paper-grain.png      laid over every page at low opacity: the uneven bite
                         of a hand-fed letterpress, which varies ink density
                         across the sheet rather than leaving it flat.

Every spatial scale is held in inches and converted at the chosen resolution,
so the look does not change with DPI. A first version held the scales in
pixels, and a 150 dpi build had a mottle twice as coarse as the 300 dpi one.

Run:  python3 make-paper.py [dpi]      default 150
"""

import sys
import numpy as np
from PIL import Image
from scipy import ndimage as ndi

# Measured from the facsimile.
PAPER = np.array([249.4, 239.3, 200.3])
INK = np.array([56.2, 45.2, 41.5])
PAPER_SD = 2.1

SHEET_IN = (5.0, 7.5)
DPI = int(sys.argv[1]) if len(sys.argv) > 1 else 150
W, H = int(SHEET_IN[0] * DPI), int(SHEET_IN[1] * DPI)


def px(inches):
    """A spatial scale given in inches, in pixels at this resolution."""
    return inches * DPI


rng = np.random.default_rng(1878)


def smooth_noise(shape, sigma_in, amp):
    """Zero-mean noise band-limited to a scale of `sigma_in` inches."""
    n = rng.standard_normal(shape)
    n = ndi.gaussian_filter(n, px(sigma_in))
    s = n.std()
    return (n / s) * amp if s > 0 else n


def ground():
    img = np.zeros((H, W, 3))
    img[:] = PAPER

    # Low-frequency mottle: the sheet is not uniform across its area.
    img += smooth_noise((H, W), sigma_in=0.133, amp=1.2)[:, :, None]

    # Wove grain. Victorian book paper of this class is wove, not laid, so the
    # fine structure is isotropic and carries no chain lines.
    img += smooth_noise((H, W), sigma_in=0.0027, amp=PAPER_SD)[:, :, None]

    # Age darkens and warms the edges of a bound leaf more than its centre.
    yy, xx = np.mgrid[0:H, 0:W]
    r = np.hypot((xx - W / 2) / (W / 2), (yy - H / 2) / (H / 2))
    edge = np.clip((r - 0.62) / 0.80, 0, 1) ** 2
    img -= edge[:, :, None] * np.array([5.0, 7.0, 10.0])

    # Foxing: sparse warm specks, as on the original. Density per square inch
    # and speck size in inches, so the count and look hold at any DPI.
    spots = rng.random((H, W)) < (0.00015 * (300.0 / DPI) ** 2)
    spots = ndi.gaussian_filter(spots.astype(float), px(0.0073))
    if spots.max() > 0:
        spots /= spots.max()
    img -= spots[:, :, None] * np.array([26.0, 34.0, 42.0])

    return Image.fromarray(np.clip(img, 0, 255).astype(np.uint8), "RGB")


def grain():
    """Overlay carrying the unevenness of the impression.

    A hand-fed press does not lay ink at constant density across a sheet. The
    overlay is the ink colour at a low, spatially varying alpha, so it darkens
    where the bite was heavier and leaves the sheet alone elsewhere.
    """
    # Amplitude is held to the measured paper variation: sd 2.1 per channel
    # against a 249-level ground is 0.84 per cent, so the overlay peaks near
    # 2 per cent rather than the 7.5 per cent a first attempt used, which read
    # as staining rather than as an uneven bite.
    a = smooth_noise((H, W), sigma_in=0.087, amp=1.0)
    a = np.clip(0.010 + 0.008 * a, 0.0, 0.022)
    a += np.clip(smooth_noise((H, W), sigma_in=0.0023, amp=0.004), 0, None)

    rgba = np.zeros((H, W, 4))
    rgba[:, :, :3] = INK
    rgba[:, :, 3] = np.clip(a, 0, 1) * 255
    return Image.fromarray(rgba.astype(np.uint8), "RGBA")


if __name__ == "__main__":
    ground().save("paper-ground.jpg", quality=88, dpi=(DPI, DPI))
    grain().save("paper-grain.png", optimize=True, dpi=(DPI, DPI))
    print(f"paper-ground.jpg and paper-grain.png written at {W}x{H} px, {DPI} dpi")
    print(f"paper #{int(PAPER[0]):02x}{int(PAPER[1]):02x}{int(PAPER[2]):02x}  "
          f"ink #{int(INK[0]):02x}{int(INK[1]):02x}{int(INK[2]):02x}")
