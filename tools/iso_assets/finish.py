"""How the surface of a model looks. The default is plain matte paint; the style of a game is a subclass of its own."""
from .mesh import FACET, mesh_of


def linear(channel):
    """A channel of a color, 0 to 255, as light."""
    channel /= 255
    return channel / 12.92 if channel <= 0.04045 else ((channel + 0.055) / 1.055) ** 2.4


def light_of(color):
    """`#rrggbb` as the (red, green, blue, 1) that Blender works with."""
    return tuple(linear(int(color[k:k + 2], 16)) for k in (1, 3, 5)) + (1.0,)


class Finish:
    """The defaults are attributes: pass the ones you change, or write a subclass.

    A subclass can also change the material of each color in `surface`, and the form of each object in `form`.
    """

    roughness = 1.0  # 0 is a mirror and 1 is matte
    specular = 0.0  # strength of the highlights
    facet = FACET  # voxels of the longest straight side in the outline of something round
    glow = {}  # strength of the light that a color gives: {"#ffcc66": 2.0}

    def __init__(self, **changes):
        for name, value in changes.items():
            if name.startswith("_") or not hasattr(type(self), name) or callable(getattr(type(self), name)):
                raise TypeError(f"{type(self).__name__} has no setting called {name!r}")
            setattr(self, name, value)

    def mesh(self, shapes):
        """One mesh with every shape, as round as this finish has them."""
        return mesh_of(shapes, self.facet)

    def surface(self, material, shader, color):
        """Changes the material of a color. `shader` is its Principled BSDF node."""

    def form(self, obj):
        """Changes the form of an object, with modifiers."""

    def material(self, color, bare=False):
        """The Blender material of a color; a `bare` one is always plain matte paint."""
        import bpy
        material = bpy.data.materials.new(color)
        material.use_nodes = True
        shader = material.node_tree.nodes["Principled BSDF"]
        shader.inputs["Base Color"].default_value = light_of(color)
        shader.inputs["Roughness"].default_value = 1.0 if bare else self.roughness
        shader.inputs["Specular IOR Level"].default_value = 0.0 if bare else self.specular
        if not bare:
            self.surface(material, shader, color)
        strength = {key.lower(): value for key, value in self.glow.items()}.get(color.lower(), 0.0)
        if strength:
            shader.inputs["Emission Color"].default_value = light_of(color)
            shader.inputs["Emission Strength"].default_value = strength
        return material
