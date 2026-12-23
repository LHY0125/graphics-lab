"""将 Poly Haven Antique Ceramic Vase 01 源文件导出为项目运行用 OBJ。

在仓库根目录运行：
    blender -b -P assets/blender/prepare_vase.py

输出：
    assets/antique_vase.obj

源文件：
    assets/blender/antique_ceramic_vase_01.blend
来源与许可见同目录 ANTIQUE_CERAMIC_VASE_01.txt。
"""

from pathlib import Path

import bpy
from mathutils import Matrix, Vector

ROOT = Path(__file__).resolve().parents[2]
SOURCE = ROOT / "assets" / "blender" / "antique_ceramic_vase_01.blend"
OBJ_PATH = ROOT / "assets" / "antique_vase.obj"
WIREFRAME_PATH = ROOT / "assets" / "antique_vase_wireframe.obj"
OBJECT_NAME = "antique_ceramic_vase_01"
WIREFRAME_RATIO = 0.022


def main():
    bpy.ops.wm.open_mainfile(filepath=str(SOURCE))
    obj = bpy.data.objects.get(OBJECT_NAME)
    if obj is None:
        raise RuntimeError(f"源文件中找不到对象 {OBJECT_NAME}")

    bpy.ops.object.select_all(action="DESELECT")
    obj.select_set(True)
    bpy.context.view_layer.objects.active = obj
    bpy.ops.object.transform_apply(location=False, rotation=True, scale=True)

    # 源文件由四边形组成；三角化后导出，确保与 Rust OBJ 加载器一致。
    modifier = obj.modifiers.new(name="Triangulate", type="TRIANGULATE")
    bpy.ops.object.modifier_apply(modifier=modifier.name)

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
    print(f"exported {OBJ_PATH}")

    # 线框笼取自同一网格，减面后仍按完整模型的包围盒做同样的居中与缩放，
    # 使线框格的轮廓与实体格严格对齐。
    positions = [vertex.co.copy() for vertex in obj.data.vertices]
    min_co = Vector((min(v[i] for v in positions) for i in range(3)))
    max_co = Vector((max(v[i] for v in positions) for i in range(3)))
    center = (min_co + max_co) * 0.5
    max_distance = max(abs(v[i] - center[i]) for v in positions for i in range(3))
    if max_distance <= 0.0:
        raise RuntimeError("无法为退化模型计算可视化归一化尺度")

    wire = obj.copy()
    wire.data = obj.data.copy()
    bpy.context.collection.objects.link(wire)
    wire.name = "antique_ceramic_vase_01_wireframe"
    bpy.ops.object.select_all(action="DESELECT")
    wire.select_set(True)
    bpy.context.view_layer.objects.active = wire
    modifier = wire.modifiers.new(name="WireframeCage", type="DECIMATE")
    modifier.decimate_type = "COLLAPSE"
    modifier.ratio = WIREFRAME_RATIO
    modifier.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=modifier.name)
    wire.data.transform(Matrix.Scale(1.0 / max_distance, 4) @ Matrix.Translation(-center))

    bpy.ops.wm.obj_export(
        filepath=str(WIREFRAME_PATH),
        export_selected_objects=True,
        export_uv=False,
        export_normals=False,
        export_materials=False,
        export_triangulated_mesh=True,
        forward_axis="NEGATIVE_Z",
        up_axis="Y",
    )
    print(f"exported {WIREFRAME_PATH}")


if __name__ == "__main__":
    main()
