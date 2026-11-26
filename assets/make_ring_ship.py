"""生成环状飞船 assets/ring.obj。

一、模型构成（局部坐标，环面在 XY 平面，前进方向 −Z）：
  外环   ：环面，半径 1.0、管径 0.10，32×8 段
  内环   ：结构环，半径 0.62、管径 0.045，24×6 段
  辐条   ：6 根，从轮毂到外环，矩形截面
  轮毂   ：六棱柱，半径 0.26、长 0.56
  尾喷口 ：轮毂后端的截锥，朝 +Z（相机一侧）
  吊舱   ：外环上 4 个方形短舱
二、朝向：+Z 是机尾，所以从后方跟拍时看到的是环背与喷口。
"""

import math

verts = []
faces = []


def v(x, y, z):
    verts.append((x, y, z))
    return len(verts)


def quad(a, b, c, d):
    faces.append((a, b, c))
    faces.append((a, c, d))


def torus(major, tube, seg_major, seg_minor, z_center=0.0):
    """绕 Z 轴的环面。"""
    rings = []
    for i in range(seg_major):
        a = 2 * math.pi * i / seg_major
        ca, sa = math.cos(a), math.sin(a)
        ring = []
        for j in range(seg_minor):
            b = 2 * math.pi * j / seg_minor
            cb, sb = math.cos(b), math.sin(b)
            r = major + tube * cb
            ring.append(v(r * ca, r * sa, z_center + tube * sb))
        rings.append(ring)
    for i in range(seg_major):
        A, B = rings[i], rings[(i + 1) % seg_major]
        for j in range(seg_minor):
            k = (j + 1) % seg_minor
            quad(A[j], B[j], B[k], A[k])


def box(center, half, angle=0.0):
    """沿 Z 轴的长方体，绕 Z 轴旋转 angle。"""
    cx, cy, cz = center
    hx, hy, hz = half
    ca, sa = math.cos(angle), math.sin(angle)
    pts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (-1, 1):
                x, y = sx * hx, sy * hy
                pts.append(v(cx + x * ca - y * sa, cy + x * sa + y * ca, cz + sz * hz))
    # 顶点编号顺序：(sx,sy,sz) 二进制 -> 0..7
    p = pts
    quad(p[0], p[1], p[3], p[2])  # -Z
    quad(p[4], p[6], p[7], p[5])  # +Z
    quad(p[0], p[4], p[5], p[1])  # -Y
    quad(p[2], p[3], p[7], p[6])  # +Y
    quad(p[0], p[2], p[6], p[4])  # -X
    quad(p[1], p[5], p[7], p[3])  # +X


def prism(radius, z0, z1, sides):
    """沿 Z 的棱柱，两端封口。"""
    bottom = [v(radius * math.cos(2 * math.pi * i / sides),
                radius * math.sin(2 * math.pi * i / sides), z0) for i in range(sides)]
    top = [v(radius * math.cos(2 * math.pi * i / sides),
             radius * math.sin(2 * math.pi * i / sides), z1) for i in range(sides)]
    c0 = v(0.0, 0.0, z0)
    c1 = v(0.0, 0.0, z1)
    for i in range(sides):
        j = (i + 1) % sides
        quad(bottom[i], bottom[j], top[j], top[i])
        faces.append((c0, bottom[j], bottom[i]))
        faces.append((c1, top[i], top[j]))


def cone(r_big, r_small, z0, z1, sides):
    """截锥（喷口），z0 端半径 r_big。"""
    a = [v(r_big * math.cos(2 * math.pi * i / sides), r_big * math.sin(2 * math.pi * i / sides), z0)
         for i in range(sides)]
    b = [v(r_small * math.cos(2 * math.pi * i / sides), r_small * math.sin(2 * math.pi * i / sides), z1)
         for i in range(sides)]
    ca = v(0.0, 0.0, z0)
    cb = v(0.0, 0.0, z1)
    for i in range(sides):
        j = (i + 1) % sides
        quad(a[i], a[j], b[j], b[i])
        faces.append((ca, a[j], a[i]))
        faces.append((cb, b[i], b[j]))


# ---- 主体 ----
torus(1.00, 0.100, 32, 8)          # 外环
torus(0.62, 0.045, 24, 6)          # 内结构环

# ---- 辐条 ----
for k in range(6):
    a = 2 * math.pi * k / 6 + math.pi / 6
    mid = 0.62
    box((mid * math.cos(a), mid * math.sin(a), 0.0), (0.36, 0.05, 0.045), angle=a)

# ---- 吊舱 ----
for k in range(4):
    a = 2 * math.pi * k / 4 + math.pi / 4
    box((0.90 * math.cos(a), 0.90 * math.sin(a), 0.0), (0.14, 0.09, 0.14), angle=a)

# ---- 轮毂与喷口 ----
prism(0.26, -0.28, 0.28, 6)
cone(0.20, 0.11, 0.28, 0.58, 6)
# 前后两根短桅杆
box((0.0, 0.0, -0.40), (0.035, 0.035, 0.16))
box((0.0, 0.62, 0.0), (0.03, 0.20, 0.03))

lines = ["# 程序化生成的环状飞船：外环 + 内环 + 6 辐条 + 4 吊舱 + 轮毂 + 尾喷口"]
for x, y, z in verts:
    lines.append(f"v {x:.4f} {y:.4f} {z:.4f}")
for a, b, c in faces:
    lines.append(f"f {a} {b} {c}")
open("assets/ring.obj", "w", encoding="utf-8").write("\n".join(lines) + "\n")
print(f"顶点 {len(verts)}  三角形 {len(faces)}")
