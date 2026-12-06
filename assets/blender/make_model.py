"""生成 F4 页使用的 Blender 模型、UV 与贴图。

在仓库根目录运行：
    blender -b -P assets/blender/make_model.py

输出：
    assets/blender_model.obj
    assets/blender_model_texture.png
    assets/blender_model.blend
"""

import math
import os
from pathlib import Path

import bpy

ROOT = Path(__file__).resolve().parents[2]
OBJ_PATH = ROOT / "assets" / "blender_model.obj"
PNG_PATH = ROOT / "assets" / "blender_model_texture.png"
NORMAL_PATH = ROOT / "assets" / "blender_model_normal.png"
AO_PATH = ROOT / "assets" / "blender_model_ao.png"
ROUGHNESS_PATH = ROOT / "assets" / "blender_model_roughness.png"
METALLIC_PATH = ROOT / "assets" / "blender_model_metallic.png"
EMISSIVE_PATH = ROOT / "assets" / "blender_model_emissive.png"
BLEND_PATH = ROOT / "assets" / "blender_model.blend"
TEXTURE_SIZE = 512


def reset_scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def apply_bevel(obj, width, segments=2):
    if width <= 0.0:
        return
    modifier = obj.modifiers.new(name="Bevel", type="BEVEL")
    modifier.width = width
    modifier.segments = segments
    modifier.limit_method = "ANGLE"
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.modifier_apply(modifier=modifier.name)


def cube(name, location, dimensions, bevel=0.0, rotation=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=location, rotation=rotation)
    obj = bpy.context.object
    obj.name = name
    obj.scale = dimensions
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    apply_bevel(obj, bevel)
    return obj


def cylinder(name, location, radius, depth, bevel=0.0, vertices=24, rotation=(0.0, 0.0, 0.0)):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=vertices,
        radius=radius,
        depth=depth,
        location=location,
        rotation=rotation,
    )
    obj = bpy.context.object
    obj.name = name
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
    apply_bevel(obj, bevel)
    return obj


def make_texture():
    """生成赛博工业面板贴图；像素由函数确定，重复运行结果一致。"""
    image = bpy.data.images.new("GraphicsLabCrate", width=TEXTURE_SIZE, height=TEXTURE_SIZE, alpha=True)
    pixels = [0.0] * (TEXTURE_SIZE * TEXTURE_SIZE * 4)
    for y in range(TEXTURE_SIZE):
        for x in range(TEXTURE_SIZE):
            u = x / TEXTURE_SIZE
            v = y / TEXTURE_SIZE
            # 深蓝金属底，带轻微纵向明暗与确定性噪声。
            grain = 0.5 + 0.5 * math.sin(x * 0.31 + y * 0.17) * math.sin(y * 0.23)
            base = (
                0.055 + 0.035 * grain + 0.025 * v,
                0.085 + 0.050 * grain + 0.035 * v,
                0.120 + 0.070 * grain + 0.040 * v,
            )
            # 16 像素细网格与 64 像素主面板线，避免 UV 岛落在大块纯色上。
            if x % 64 < 1 or y % 64 < 1:
                base = (0.22, 0.31, 0.37)
            elif x % 16 < 1 or y % 16 < 1:
                base = (0.14, 0.21, 0.27)
            # 窄斜纹：金色和青色交替，沿 v 方向分成多条带。
            stripe = (x + y) % 32
            if stripe < 5 and (y // 48) % 3 != 0:
                base = (0.92, 0.55, 0.13) if (x // 16) % 2 == 0 else (0.08, 0.55, 0.68)
            # 32 像素小色块，给每个岛屿增加局部强调色。
            cell = (x // 32, y // 32)
            selector = (cell[0] * 7 + cell[1] * 11) % 19
            if selector == 0:
                base = (0.08, 0.46, 0.60)
            elif selector == 5:
                base = (0.55, 0.30, 0.10)
            # 细小螺栓高光点。
            if (x + 7) % 64 < 2 and (y + 11) % 64 < 2:
                base = (0.78, 0.86, 0.88)
            offset = (y * TEXTURE_SIZE + x) * 4
            pixels[offset : offset + 4] = [base[0], base[1], base[2], 1.0]
    image.pixels.foreach_set(pixels)
    image.filepath_raw = str(PNG_PATH)
    image.file_format = "PNG"
    image.save()
    return image


def make_high_poly(model):
    """复制低模并增加细分、噪声位移，作为烘焙法线的高模源。"""
    bpy.ops.object.select_all(action="DESELECT")
    model.select_set(True)
    bpy.context.view_layer.objects.active = model
    bpy.ops.object.duplicate()
    high = bpy.context.object
    high.name = "GraphicsLabCrateHigh"
    # 简单细分只增加采样密度，不改变硬表面轮廓。
    subdivision = high.modifiers.new("HighSubdivision", "SUBSURF")
    subdivision.subdivision_type = "SIMPLE"
    subdivision.levels = 2
    subdivision.render_levels = 2
    bpy.ops.object.modifier_apply(modifier=subdivision.name)
    # 细颗粒位移沿法线向外，为低模烘焙出表面微结构。
    texture = bpy.data.textures.new("HighFrequencyDetail", "CLOUDS")
    texture.noise_scale = 0.11
    texture.noise_depth = 3
    displace = high.modifiers.new("HighFrequencyDisplace", "DISPLACE")
    displace.texture = texture
    displace.texture_coords = "GLOBAL"
    displace.direction = "NORMAL"
    displace.mid_level = 0.0
    displace.strength = 0.035
    bpy.ops.object.modifier_apply(modifier=displace.name)
    bpy.ops.object.shade_smooth()
    return high


def bake_normal(low, high):
    """把高模表面法线烘焙到低模的 UV 上，输出切线空间 PNG。"""
    normal = bpy.data.images.new(
        "GraphicsLabNormal", width=TEXTURE_SIZE, height=TEXTURE_SIZE, alpha=True
    )
    normal.colorspace_settings.name = "Non-Color"
    bake_material = bpy.data.materials.new("NormalBakeTarget")
    bake_material.use_nodes = True
    nodes = bake_material.node_tree.nodes
    links = bake_material.node_tree.links
    for node in list(nodes):
        nodes.remove(node)
    output = nodes.new("ShaderNodeOutputMaterial")
    shader = nodes.new("ShaderNodeBsdfPrincipled")
    image_node = nodes.new("ShaderNodeTexImage")
    image_node.image = normal
    nodes.active = image_node
    links.new(shader.outputs["BSDF"], output.inputs["Surface"])

    original_materials = [slot.material for slot in low.material_slots]
    low.data.materials.clear()
    low.data.materials.append(bake_material)
    bpy.context.view_layer.objects.active = low
    bpy.ops.object.select_all(action="DESELECT")
    low.select_set(True)
    high.select_set(True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 1
    scene.render.bake.margin = 16
    scene.render.bake.use_selected_to_active = True
    scene.render.bake.cage_extrusion = 0.05
    scene.render.bake.max_ray_distance = 0.5
    bpy.ops.object.bake(
        type="NORMAL",
        normal_space="TANGENT",
        use_selected_to_active=True,
        cage_extrusion=0.05,
        max_ray_distance=0.5,
        margin=16,
    )
    normal.filepath_raw = str(NORMAL_PATH)
    normal.file_format = "PNG"
    normal.save()
    # 恢复低模的基色材质，烘焙临时材质只用于写图。
    low.data.materials.clear()
    for material in original_materials:
        low.data.materials.append(material)
    return normal


def make_surface_maps():
    """生成粗糙度与金属度灰度贴图，面板/斜纹/铆钉与基色贴图对齐。"""
    roughness = bpy.data.images.new(
        "GraphicsLabRoughness", width=TEXTURE_SIZE, height=TEXTURE_SIZE, alpha=True
    )
    metallic = bpy.data.images.new(
        "GraphicsLabMetallic", width=TEXTURE_SIZE, height=TEXTURE_SIZE, alpha=True
    )
    roughness.colorspace_settings.name = "Non-Color"
    metallic.colorspace_settings.name = "Non-Color"
    roughness_pixels = [0.0] * (TEXTURE_SIZE * TEXTURE_SIZE * 4)
    metallic_pixels = [0.0] * (TEXTURE_SIZE * TEXTURE_SIZE * 4)

    def values(x, y):
        grain = 0.5 + 0.5 * math.sin(x * 0.31 + y * 0.17) * math.sin(y * 0.23)
        rough = 0.30 + 0.08 * grain
        metal = 0.82
        # 面板接缝更粗糙、金属度更低，模拟积灰的缝隙。
        if x % 64 < 1 or y % 64 < 1:
            rough, metal = 0.62, 0.42
        elif x % 16 < 1 or y % 16 < 1:
            rough, metal = 0.46, 0.62
        # 斜纹是喷漆区域：高粗糙、非金属。
        if (x + y) % 32 < 5 and (y // 48) % 3 != 0:
            rough, metal = 0.52, 0.02
        # 32 像素色块中少量铜色/暗色区域。
        cell = (x // 32, y // 32)
        selector = (cell[0] * 7 + cell[1] * 11) % 19
        if selector == 0:
            rough, metal = 0.58, 0.12
        elif selector == 5:
            rough, metal = 0.38, 0.72
        # 铆钉是抛光金属。
        if (x + 7) % 64 < 2 and (y + 11) % 64 < 2:
            rough, metal = 0.18, 0.98
        return rough, metal

    for y in range(TEXTURE_SIZE):
        for x in range(TEXTURE_SIZE):
            rough, metal = values(x, y)
            offset = (y * TEXTURE_SIZE + x) * 4
            roughness_pixels[offset : offset + 4] = [rough, rough, rough, 1.0]
            metallic_pixels[offset : offset + 4] = [metal, metal, metal, 1.0]
    roughness.pixels.foreach_set(roughness_pixels)
    metallic.pixels.foreach_set(metallic_pixels)
    roughness.filepath_raw = str(ROUGHNESS_PATH)
    roughness.file_format = "PNG"
    roughness.save()
    metallic.filepath_raw = str(METALLIC_PATH)
    metallic.file_format = "PNG"
    metallic.save()
    return roughness, metallic


def make_emissive_map():
    """生成自发光 RGB 贴图：只让斜纹和少量色块发亮。"""
    image = bpy.data.images.new(
        "GraphicsLabEmissive", width=TEXTURE_SIZE, height=TEXTURE_SIZE, alpha=True
    )
    pixels = [0.0] * (TEXTURE_SIZE * TEXTURE_SIZE * 4)
    for y in range(TEXTURE_SIZE):
        for x in range(TEXTURE_SIZE):
            r = g = b = 0.0
            # 与基色贴图同方向的斜向发光条。
            if (x + y) % 32 < 5 and (y // 48) % 3 != 0:
                if (x // 16) % 2 == 0:
                    r, g, b = 0.95, 0.38, 0.06
                else:
                    r, g, b = 0.04, 0.62, 0.86
            # 少量面板灯。
            cell = (x // 32, y // 32)
            selector = (cell[0] * 7 + cell[1] * 11) % 19
            if selector == 0:
                r, g, b = 0.04, 0.36, 0.52
            elif selector == 5:
                r, g, b = 0.48, 0.22, 0.04
            offset = (y * TEXTURE_SIZE + x) * 4
            pixels[offset : offset + 4] = [r, g, b, 1.0]
    image.pixels.foreach_set(pixels)
    image.filepath_raw = str(EMISSIVE_PATH)
    image.file_format = "PNG"
    image.save()
    return image


def make_material(image):
    material = bpy.data.materials.new("BlenderCrateImage")
    material.use_nodes = True
    nodes = material.node_tree.nodes
    links = material.node_tree.links
    for node in list(nodes):
        nodes.remove(node)
    output = nodes.new("ShaderNodeOutputMaterial")
    output.location = (420, 0)
    shader = nodes.new("ShaderNodeBsdfPrincipled")
    shader.location = (180, 0)
    shader.inputs["Metallic"].default_value = 0.35
    shader.inputs["Roughness"].default_value = 0.48
    texture = nodes.new("ShaderNodeTexImage")
    texture.location = (-120, 0)
    texture.image = image
    texture.interpolation = "Linear"
    links.new(texture.outputs["Color"], shader.inputs["Base Color"])
    links.new(shader.outputs["BSDF"], output.inputs["Surface"])
    return material


def build_model(material):
    parts = []
    # 主体与前后装甲板。
    parts.append(cube("Hull", (0.0, 0.0, 0.0), (2.45, 1.60, 2.45), bevel=0.10, rotation=(0, 0, 0)))
    parts.append(cube("FrontPlate", (0.0, 0.84, 0.02), (2.10, 0.12, 1.95), bevel=0.04))
    parts.append(cube("BackPlate", (0.0, -0.84, 0.02), (2.10, 0.12, 1.95), bevel=0.04))
    # 四条竖向护角。
    for x in (-1.20, 1.20):
        for y in (-0.73, 0.73):
            parts.append(cube(f"Rail_{x}_{y}", (x, y, 0.0), (0.18, 0.18, 2.52), bevel=0.025))
    # 顶盖、底座与脚垫。
    parts.append(cube("TopCap", (0.0, 0.0, 1.30), (2.24, 1.48, 0.16), bevel=0.035))
    parts.append(cube("BottomBase", (0.0, 0.0, -1.30), (2.24, 1.48, 0.16), bevel=0.035))
    for x in (-1.02, 1.02):
        for y in (-0.62, 0.62):
            parts.append(cube(f"Foot_{x}_{y}", (x, y, -1.43), (0.24, 0.24, 0.12), bevel=0.015))
    # 正面圆形徽标与一圈螺栓。
    emblem_rot = (math.pi / 2, 0.0, 0.0)
    parts.append(cylinder("EmblemOuter", (0.0, 0.94, 0.10), 0.43, 0.10, bevel=0.02, vertices=32, rotation=emblem_rot))
    parts.append(cylinder("EmblemInner", (0.0, 1.01, 0.10), 0.27, 0.10, bevel=0.012, vertices=32, rotation=emblem_rot))
    for i in range(8):
        angle = math.tau * i / 8.0
        parts.append(
            cylinder(
                f"Bolt_{i}",
                (0.57 * math.cos(angle), 0.98, 0.10 + 0.57 * math.sin(angle)),
                0.045,
                0.08,
                bevel=0.008,
                vertices=12,
                rotation=emblem_rot,
            )
        )
    # 顶部提手与两侧散热鳍片。
    for x in (-0.58, 0.58):
        parts.append(cube(f"HandlePost_{x}", (x, 0.0, 1.48), (0.12, 0.16, 0.34), bevel=0.02))
    parts.append(cube("HandleBar", (0.0, 0.0, 1.66), (1.28, 0.16, 0.13), bevel=0.02))
    for side in (-1.29, 1.29):
        for z in (-0.45, 0.0, 0.45):
            parts.append(cube(f"Vent_{side}_{z}", (side, 0.0, z), (0.08, 0.92, 0.10), bevel=0.012))
    # 统一赋材质后合并，导出时只保留一个 mesh 对象。
    for part in parts:
        part.data.materials.append(material)
    bpy.ops.object.select_all(action="SELECT")
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    model = bpy.context.object
    model.name = "GraphicsLabCrate"
    # 平直着色让倒角保留硬表面轮廓；导出时仍写入逐面法线。
    bpy.ops.object.shade_flat()
    # Blender 的 +Y 在 OBJ 轴转换后朝向 -Z；转 180° 让带徽标的正面朝向
    # 程序的 +Z 相机，同时保持模型仍然 Y-up。
    model.rotation_euler[2] = math.pi
    bpy.context.view_layer.objects.active = model
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=False)
    return model


def unwrap(model):
    bpy.context.view_layer.objects.active = model
    model.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    # Smart UV Project 按面法线分岛并自动打包，适合多零件硬表面模型。
    bpy.ops.uv.smart_project(
        angle_limit=math.radians(66.0),
        island_margin=0.018,
        correct_aspect=True,
        scale_to_bounds=False,
    )
    bpy.ops.object.mode_set(mode="OBJECT")


def bake_ao(low, high):
    """在低模 UV 上烘焙环境光遮蔽，作为额外的灰度乘子。"""
    ao = bpy.data.images.new(
        "GraphicsLabAO", width=TEXTURE_SIZE, height=TEXTURE_SIZE, alpha=True
    )
    ao.colorspace_settings.name = "Non-Color"
    bake_material = bpy.data.materials.new("AOBakeTarget")
    bake_material.use_nodes = True
    nodes = bake_material.node_tree.nodes
    links = bake_material.node_tree.links
    for node in list(nodes):
        nodes.remove(node)
    output = nodes.new("ShaderNodeOutputMaterial")
    shader = nodes.new("ShaderNodeBsdfPrincipled")
    image_node = nodes.new("ShaderNodeTexImage")
    image_node.image = ao
    nodes.active = image_node
    links.new(shader.outputs["BSDF"], output.inputs["Surface"])

    original_materials = [slot.material for slot in low.material_slots]
    low.data.materials.clear()
    low.data.materials.append(bake_material)
    # AO 只看低模自身，避免高模与低模重叠产生自遮蔽。
    high.hide_render = True
    high.hide_set(True)
    bpy.ops.object.select_all(action="DESELECT")
    low.select_set(True)
    bpy.context.view_layer.objects.active = low
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.device = "CPU"
    scene.cycles.samples = 32
    scene.render.bake.margin = 16
    scene.render.bake.use_selected_to_active = False
    # AO 的“环境”来自世界背景；默认世界为黑会导致大面积无意义的纯黑。
    if scene.world is None:
        scene.world = bpy.data.worlds.new("AOWorld")
    scene.world.use_nodes = True
    background = scene.world.node_tree.nodes.get("Background")
    if background is not None:
        background.inputs["Color"].default_value = (1.0, 1.0, 1.0, 1.0)
        background.inputs["Strength"].default_value = 1.0
    bpy.ops.object.bake(type="AO", margin=16)
    ao.filepath_raw = str(AO_PATH)
    ao.file_format = "PNG"
    ao.save()
    low.data.materials.clear()
    for material in original_materials:
        low.data.materials.append(material)
    high.hide_render = False
    high.hide_set(False)
    return ao


def export(model):
    bpy.ops.object.select_all(action="DESELECT")
    model.select_set(True)
    bpy.context.view_layer.objects.active = model
    bpy.ops.wm.obj_export(
        filepath=str(OBJ_PATH),
        export_selected_objects=True,
        export_uv=True,
        export_normals=True,
        export_materials=False,
        export_triangulated_mesh=True,
        forward_axis="NEGATIVE_Z",
        up_axis="Y",
    )
    bpy.ops.wm.save_as_mainfile(filepath=str(BLEND_PATH))


def main():
    reset_scene()
    image = make_texture()
    roughness, metallic = make_surface_maps()
    emissive = make_emissive_map()
    material = make_material(image)
    model = build_model(material)
    unwrap(model)
    high = make_high_poly(model)
    bake_normal(model, high)
    bake_ao(model, high)
    export(model)
    mesh = model.data
    print(f"BLENDER_MODEL verts={len(mesh.vertices)} faces={len(mesh.polygons)} uv_layers={len(mesh.uv_layers)}")
    print(f"HIGH_POLY verts={len(high.data.vertices)} faces={len(high.data.polygons)}")
    print(f"OBJ={OBJ_PATH} bytes={OBJ_PATH.stat().st_size}")
    print(f"PNG={PNG_PATH} bytes={PNG_PATH.stat().st_size}")
    print(f"NORMAL={NORMAL_PATH} bytes={NORMAL_PATH.stat().st_size}")
    print(f"AO={AO_PATH} bytes={AO_PATH.stat().st_size}")
    print(f"ROUGHNESS={ROUGHNESS_PATH} bytes={ROUGHNESS_PATH.stat().st_size}")
    print(f"METALLIC={METALLIC_PATH} bytes={METALLIC_PATH.stat().st_size}")
    print(f"EMISSIVE={EMISSIVE_PATH} bytes={EMISSIVE_PATH.stat().st_size}")
    print(f"BLEND={BLEND_PATH} bytes={BLEND_PATH.stat().st_size}")


if __name__ == "__main__":
    main()
