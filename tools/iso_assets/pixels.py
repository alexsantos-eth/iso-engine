"""What is done to the pixels of artwork so that it can be filtered, shrunk and drawn side by side without lines."""
import numpy as np
from PIL import Image, ImageFilter


def bleed(pixels, rings):
    """RGBA pixels with the color of their edges spread into the empty ones around them, ring by ring.

    The GPU mixes the pixels of an edge with the empty ones next to it. Empty pixels are black, so without this every
    outline has a dark fringe. Nothing new is drawn: the alpha stays.
    """
    color = pixels[..., :3].astype(np.float32)
    drawn = pixels[..., 3] > 0
    known = drawn.copy()
    for _ in range(rings):
        total, count = np.zeros_like(color), np.zeros(known.shape, np.float32)
        weighted = color * known[..., None]
        for down in (-1, 0, 1):
            for along in (-1, 0, 1):
                if down or along:
                    total += np.roll(np.roll(weighted, down, 0), along, 1)
                    count += np.roll(np.roll(known, down, 0), along, 1)
        fill = ~known & (count > 0)
        color[fill] = total[fill] / count[fill, None]
        known |= fill
    out = pixels.copy()
    out[..., :3] = np.where(drawn[..., None], pixels[..., :3], color.round().astype(np.uint8))
    return out


def bleed_image(image, rings):
    """The same for an image."""
    return Image.fromarray(bleed(np.asarray(image), rings))


def bleed_rows(page, rows, rings):
    """The same in place, for the first `rows` of a page, which are all that is drawn on."""
    drawn = page.crop((0, 0, page.width, rows))
    page.paste(bleed_image(drawn, rings), (0, 0))


def covered(normals, rings):
    """Normals of a pose, spread around it and marked with an alpha of 255 as far as they were spread."""
    flat = bleed_image(normals, rings)
    mark = normals.getchannel("A").point(lambda alpha: 255 if alpha > 0 else 0)
    flat.putalpha(mark.filter(ImageFilter.MaxFilter(2 * rings + 1)))
    return flat


def settle_columns(normals, columns):
    """Normals whose outermost columns repeat the ones next to them.

    The normals of a block bend at its sides. Next to another block, that bend would be a dark line.
    """
    if columns <= 0 or normals.width <= 2 * columns:
        return normals
    pixels = np.asarray(normals).copy()
    pixels[:, :columns, :3] = pixels[:, columns:columns + 1, :3]
    pixels[:, -columns:, :3] = pixels[:, -columns - 1:-columns, :3]
    return Image.fromarray(pixels)


def settle_ridge(normals, rows):
    """Normals of a block whose top reaches `rows` pixels further, over the edge where its sides begin.

    The pixels of that edge mix both normals. The next block hides the side and not the edge, which would be a line.
    """
    if rows <= 0 or normals.width <= 8 * rows:
        return normals
    pixels = np.asarray(normals).copy()
    height, width = pixels.shape[:2]

    def edge(x):
        return round(width / 4 + min(x + 0.5, width - x - 0.5) / 2)

    for x in range(width):
        # In the corners the top is too thin to take anything from.
        inside = min(max(x, 4 * rows), width - 1 - 4 * rows)
        near = pixels[max(edge(inside) - rows - 1, 0), inside, :3].copy()
        pixels[max(edge(x) - rows, 0):min(edge(x) + rows, height), x, :3] = near
    return Image.fromarray(pixels)


def shrink(image, size):
    """An image at another size. Colors weigh as much as their alpha, so there is no dark fringe."""
    return image.resize(size, Image.LANCZOS)


def shrink_normals(image, size):
    """Normals at another size, with their mark still all or nothing."""
    small = shrink(image, size)
    small.putalpha(small.getchannel("A").point(lambda alpha: 255 if alpha > 0 else 0))
    return small


def _inner(color):
    """Where a block is solid and at least one pixel away from its outline."""
    solid = np.pad(color[..., 3] == 255, 1)
    inner = solid.copy()
    for down in (-1, 0, 1):
        for along in (-1, 0, 1):
            inner &= np.roll(np.roll(solid, down, 0), along, 1)
    return inner[1:-1, 1:-1]


def _spread(pixels, inner, corner):
    """Pixels with the color of the inner ones spread over the rest. The side corners, `corner` columns wide, take the
    color of the top of the block."""
    marked = np.dstack([pixels[..., :3], np.where(inner, 255, 0).astype(np.uint8)])
    out = pixels.copy()
    out[..., :3] = bleed(np.pad(marked, ((1, 1), (1, 1), (0, 0))), 4)[1:-1, 1:-1, :3]
    for side in (slice(None), slice(None, None, -1)):
        mirrored, solid = out[:, side], inner[:, side]
        outline, face = np.flatnonzero(pixels[:, side][:, 0, 3] > 0), np.flatnonzero(solid[:, 2 * corner])
        if outline.size and face.size:
            mirrored[:outline[0] + corner // 2 + 1, :corner, :3] = mirrored[face[0], 2 * corner, :3]
    return out


def close_outline(color, normals):
    """A block of the ground at half size whose outline is solid and looks like the face next to it.

    At that size the round edge of a block is twice as wide on the screen, and would be a line between two blocks.
    """
    pixels = np.asarray(color)
    inner = _inner(pixels)
    closed = _spread(pixels, inner, 4)
    closed[..., 3] = np.minimum(255, pixels[..., 3].astype(np.uint16) * 2)
    relief = np.asarray(normals)
    padded = np.pad(inner, ((0, inner.shape[0] % 2), (0, inner.shape[1] % 2)))
    whole = padded.reshape(relief.shape[0], 2, relief.shape[1], 2).all(axis=(1, 3))
    return Image.fromarray(closed), Image.fromarray(_spread(relief, whole, 2))
