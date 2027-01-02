"""The canvas all artwork is drawn on, and the pages it is packed in.

These are part of the file format: `iso_engine::assets` and `iso_engine::lighting` read them, so they are not
configuration.
"""

TILE = 128  # voxels along each side of a tile
BLOCK = 85  # voxels of a block of height
VOXEL = 4  # pixels of the canvas per voxel

TILE_WIDTH = 1024  # width of a tile on the canvas
BLOCK_HEIGHT = 341  # how far a block of height rises on the canvas
ANCHOR = (512, 256)  # the middle of the ground of the anchor tile

PAGE_WIDTH = 4096
PAGE_ROWS = 2730  # rows of colour in a page
PAGE_HEIGHT = PAGE_ROWS + PAGE_ROWS // 2  # with the normals, at half the size, under them
SCHEMA_VERSION = 2
LITE_SCALE = 2  # the artwork for phones is half the size

FACINGS = (
    "east", "east-north-east", "north-east", "north-north-east",
    "north", "north-north-west", "north-west", "west-north-west",
    "west", "west-south-west", "south-west", "south-south-west",
    "south", "south-south-east", "south-east", "east-south-east",
)


def tile_counts(tiles):
    """The three counts of a footprint such as `"3x1x5"`, each at least one."""
    counts = [max(1, int(count)) for count in (tiles or "1x1x1").split("x")[:3]]
    return tuple(counts + [1] * (3 - len(counts)))


def canvas_size(tiles):
    """Width and height, in pixels, of the canvas of a footprint given as three counts."""
    along, across, high = tiles
    return TILE_WIDTH // 2 * (along + across), TILE_WIDTH // 4 * (along + across) + BLOCK_HEIGHT * high


def ink_box(size, bounds, tiles, below=False):
    """Where artwork stands, in widths of a tile from the middle of the ground of its anchor tile.

    `bounds` are the edges of what is drawn in an image of `size` pixels. What water shows of a model is drawn on the
    same canvas and hangs `below` the ground.
    """
    along, across, high = tiles
    width, height = canvas_size(tiles)
    step_x, step_y = width / size[0], height / size[1]
    left = ANCHOR[0] - 512.0 * across + bounds[0] * step_x
    top = -float(BLOCK_HEIGHT) * high + bounds[1] * step_y
    hang = float(high) * BLOCK_HEIGHT / TILE_WIDTH if below else 0.0
    return {
        "x": _six((left - ANCHOR[0]) / TILE_WIDTH + (across - along) * 0.5),
        "y": _six((top - ANCHOR[1]) / TILE_WIDTH - (along + across - 2) * 0.25 + hang),
        "width": _six((bounds[2] - bounds[0]) * step_x / TILE_WIDTH),
        "height": _six((bounds[3] - bounds[1]) * step_y / TILE_WIDTH),
    }


def sheet_box(cell):
    """The same for the cells of a sheet, `cell` being their place on the canvas of one tile."""
    x, y, width, height = cell
    return {
        "x": _six((x - ANCHOR[0]) / TILE_WIDTH),
        "y": _six((y - BLOCK_HEIGHT - ANCHOR[1]) / TILE_WIDTH),
        "width": _six(width / TILE_WIDTH),
        "height": _six(height / TILE_WIDTH),
    }


def _six(value):
    """Rounded to six decimals, halves away from zero as Rust does."""
    scaled = value * 1e6
    whole = float(int(abs(scaled) + 0.5)) / 1e6
    return -whole if scaled < 0 else whole
