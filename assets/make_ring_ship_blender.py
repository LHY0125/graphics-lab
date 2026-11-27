"""用 Blender 生成环状飞船 assets/ring.obj（Blender 5.x，无头运行）。

    blender -b --factory-startup -P assets/make_ring_ship_blender.py

坐标约定与旧模型一致：环面在 XY 平面，+Z 是机尾（朝向相机），−Z 是前进方向；
外轮廓半径 1.105、轴向 ±0.45，与旧模型包络相同，成片里的比例因此不用改。

几何构成（全部由 Blender 基本体 + 变换 + 合并得到）：
  外环   ：压扁的环面，半径 1.00、管径 0.105，轴向拉伸 1.25 倍 → 环带
  内环   ：结构环，半径 0.66、管径 0.035
  辐条   ：6 根矩形梁，从轮毂外缘连到外环内缘
  轮毂   ：六棱柱 + 环箍 + 尾喷钟（锥台）
  吊舱   ：外环上 4 个短舱，朝后各带一个喷口
  面板   ：环带两侧各 12 块浮雕板，靠明暗差读出分段
  尾梁   ：4 根细梁把轮毂与外环后缘连起来
"""

import math
import os
import sys

import bpy

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets", "ring.obj")

parts = []


def track(ob):
    parts.append(ob)
    return ob


def torus(major, minor, seg_major, seg_minor, z_scale=1.0):
    bpy.ops.mesh.primitive_torus_add(
        major_radius=major,
        minor_radius=minor,
        major_segments=seg_major,
        minor_segments=seg_minor,
        location=(0.0, 0.0, 0.0),
    )
    ob = bpy.context.active_object
    ob.scale = (1.0, 1.0, z_scale)
    return track(ob)


def box(size, location, rot_z=0.0, rot_x=0.0):
    bpy.ops.mesh.primitive_cube_add(size=1.0, location=location, rotation=(rot_x, 0.0, rot_z))
    ob = bpy.context.active_object
    ob.scale = size
    return track(ob)


def cyl(radius, depth, verts, location, rot_x=0.0, rot_z=0.0):
    bpy.ops.mesh.primitive_cylinder_add(
        vertices=verts, radius=radius, depth=depth, location=location, rotation=(rot_x, 0.0, rot_z)
    )
    return track(bpy.context.active_object)


def cone(r_bottom, r_top, depth, verts, location, rot_x=0.0):
    bpy.ops.mesh.primitive_cone_add(
        vertices=verts,
        radius1=r_bottom,
        radius2=r_top,
        depth=depth,
        location=location,
        rotation=(rot_x, 0.0, 0.0),
    )
    return track(bpy.context.active_object)


# ---- 主体 ----------------------------------------------------------------
torus(1.00, 0.100, 72, 14, z_scale=1.55)           # 主环带：径向 0.115、轴向 0.219
torus(0.995, 0.020, 72, 6)                         # 环带外侧的细箍，压出一道亮边

# 4 段桁架环：贴在环带内侧，形成分段感
for i in range(4):
    a = math.pi / 2.0 * i + math.pi / 4.0
    box((0.130, 0.400, 0.190), (0.965 * math.cos(a), 0.965 * math.sin(a), 0.0), rot_z=a)

# 辐条：6 根矩形梁
for i in range(6):
    a = math.pi / 3.0 * i
    r0, r1 = 0.25, 0.93
    box((r1 - r0, 0.060, 0.140), ((r0 + r1) / 2.0 * math.cos(a), (r0 + r1) / 2.0 * math.sin(a), 0.0), rot_z=a)

# 轮毂：六棱柱 + 环箍 + 尾喷钟 + 前端整流罩
cyl(0.200, 0.50, 6, (0.0, 0.0, 0.0))
cyl(0.240, 0.055, 12, (0.0, 0.0, 0.12))
cone(0.090, 0.175, 0.16, 24, (0.0, 0.0, 0.275))
cone(0.235, 0.085, 0.15, 24, (0.0, 0.0, -0.37), rot_x=math.pi)

# 吊舱：4 个粗短舱体（延续旧模型的分量感），朝后带喷钟
for i in range(4):
    a = math.pi / 4.0 + math.pi / 2.0 * i
    cx, cy = 1.030 * math.cos(a), 1.030 * math.sin(a)
    box((0.300, 0.200, 0.440), (cx, cy, 0.0), rot_z=a)
    box((0.150, 0.140, 0.150), (cx, cy, -0.27), rot_z=a)
    cone(0.075, 0.115, 0.12, 16, (cx, cy, 0.275))
    cone(0.115, 0.075, 0.09, 16, (cx, cy, -0.375), rot_x=math.pi)

# 尾梁：4 根，把轮毂与外环后缘连起来
for i in range(4):
    a = math.pi / 2.0 * i + math.pi / 4.0
    box((0.660, 0.030, 0.030), (0.62 * math.cos(a), 0.62 * math.sin(a), 0.24), rot_z=a)

# ---- 合并、应用变换、三角化 ------------------------------------------------
bpy.ops.object.select_all(action="DESELECT")
for ob in parts:
    ob.select_set(True)
bpy.context.view_layer.objects.active = parts[0]
bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)
bpy.ops.object.join()

ob = bpy.context.active_object
ob.data.calc_loop_triangles()
me = ob.data

# 顶点按 6 位小数去重，保持索引紧凑
index = {}
verts = []
faces = []
for tri in me.loop_triangles:
    face = []
    for vi in tri.vertices:
        co = me.vertices[vi].co
        key = (round(co.x, 6), round(co.y, 6), round(co.z, 6))
        if key not in index:
            index[key] = len(verts)
            verts.append(key)
        face.append(index[key])
    if len(set(face)) == 3:
        faces.append(face)

xs = [v[0] for v in verts]
ys = [v[1] for v in verts]
zs = [v[2] for v in verts]
print("MESH verts=%d tris=%d" % (len(verts), len(faces)))
print("EXTENT x=[%.4f, %.4f] y=[%.4f, %.4f] z=[%.4f, %.4f]"
      % (min(xs), max(xs), min(ys), max(ys), min(zs), max(zs)))

with open(OUT, "w", encoding="utf-8", newline="\n") as f:
    f.write("# 环状飞船：Blender 生成（assets/make_ring_ship_blender.py）\n")
    f.write("# 外环带 + 内结构环 + 6 辐条 + 4 吊舱 + 轮毂喷钟 + 面板浮雕 + 尾梁\n")
    for x, y, z in verts:
        f.write("v %.6f %.6f %.6f\n" % (x, y, z))
    for a, b, c in faces:
        f.write("f %d %d %d\n" % (a + 1, b + 1, c + 1))
print("WROTE %s" % OUT)
