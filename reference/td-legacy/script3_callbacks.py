# me - this DAT
# scriptOp - the OP which is cooking

import tdu

def onSetupParameters(scriptOp):
    return

def onPulse(par):
    return

def onCook(scriptOp):
    scriptOp.clear()

    # 1. 设置输出通道
    out_x = scriptOp.appendChan('x')
    out_y = scriptOp.appendChan('y')
    out_z = scriptOp.appendChan('z')

    # 2. 安全检查：确保有两个 Input 接入
    if len(scriptOp.inputs) < 2:
        return # 如果输入不够，停止计算以防报错

    # 3. 获取输入数据 (Data Retrieval)
    # Input[0]: 鼠标/屏幕坐标 (Mouse Coordinates)
    # 假设 Input[0] 的 ch[0] 是 x, ch[1] 是 y
    in_mouse = scriptOp.inputs[0]
    mouse_x = in_mouse[0].eval()
    mouse_y = in_mouse[1].eval()

    # Input[1]: 平面信息 (Plane Info)
    # 0-2: 平面上的一点 (Point/点)
    # 3-5: 平面的法线 (Normal/法線)
    in_plane = scriptOp.inputs[1]

    # 构建平面的点位置 (Position)
    plane_p_val = tdu.Position(in_plane[0].eval(), in_plane[1].eval(), in_plane[2].eval())

    # 构建平面的法线向量 (Vector)
    plane_n_val = tdu.Vector(in_plane[3].eval(), in_plane[4].eval(), in_plane[5].eval())

    # 4. 射线生成 (Ray Casting)
    # 注意：这里的 Z=-1 和 Z=1 代表 NDC (Normalized Device Coordinates) 的近剪裁面和远剪裁面
    p_near = tdu.Position(mouse_x, mouse_y, -1)
    p_far = tdu.Position(mouse_x, mouse_y, 1)

    # 获取相机矩阵
    cam_op = op('cam1')
    if not cam_op:
        return # 找不到相机则返回

    # *注意*: 这里的 1280, 720 必须与你的 Render TOP 分辨率或窗口宽高一致
    # 建议将来改为动态获取，例如: op('render1').width, op('render1').height
    combined_matrix = cam_op.worldTransform * cam_op.projectionInverse(1280, 720)

    p_near_world = combined_matrix * p_near
    p_far_world = combined_matrix * p_far

    # 5. 计算射线 (Ray Calculation)
    ray_origin = p_near_world
    ray_direction = p_far_world - p_near_world
    ray_direction.normalize() # 归一化 (Normalization/正規化)

    # 6. 计算交点 (Intersection)
    hit_pos = intersect_plane(ray_origin, ray_direction, plane_p_val, plane_n_val)

    # 7. 写入结果
    if hit_pos is not None:
        out_x[0] = hit_pos.x
        out_y[0] = hit_pos.y
        out_z[0] = hit_pos.z
    else:
        # 如果没有相交，归零或保持上一帧 (这里暂时设为0)
        out_x[0] = 0
        out_y[0] = 0
        out_z[0] = 0

    return

def intersect_plane(ray_origin, ray_dir, plane_point, plane_normal):
    """
    计算射线与平面的交点
    """

    # 1. 计算分母：射线方向与平面法线的点积 (Dot Product/内積)
    denom = ray_dir.dot(plane_normal)

    # 2. 检查平行 (Parallel/平行)：如果分母接近 0，说明射线和平面平行
    if abs(denom) < 0.000001:
        return None

    # 3. 计算分子
    vector_to_plane = plane_point - ray_origin
    t = vector_to_plane.dot(plane_normal) / denom

    # 4. 检查方向：如果 t < 0，说明交点在射线后方
    if t < 0:
        return None

    # 5. 计算最终交点
    hit_point = ray_origin + (ray_dir * t)

    return hit_point
