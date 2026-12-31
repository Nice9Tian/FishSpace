import math

def onCook(scriptOp):
    # 清除此CHOP上一帧的所有数据
    scriptOp.clear()

    # 获取输入CHOP
    if not scriptOp.inputs:
        scriptOp.numSamples = 1
        return

    in_chop_vec = scriptOp.inputs[0]

    # 获取输入的样本数，并设置本节点(scriptOp)的样本数
    num_samples = in_chop_vec.numSamples
    scriptOp.numSamples = num_samples

    # 获取输入的通道
    in_x = in_chop_vec[0]
    in_y = in_chop_vec[1]
    in_z = in_chop_vec[2]

    # 创建输出通道
    out_rx = scriptOp.appendChan('rx')
    out_ry = scriptOp.appendChan('ry')
    out_rz = scriptOp.appendChan('rz')

    # 定义全局向上的参考向量 (世界坐标Y轴)
    global_up = tdu.Vector(0, 1, 0)

    for i in range(num_samples):
        # 1. 获取当前的前方向量 (Forward)
        forward = tdu.Vector(in_x[i], in_y[i], in_z[i])

        # 防止零向量导致的错误
        if forward.length() == 0:
            forward = tdu.Vector(1, 0, 0)

        forward.normalize()

        # 2. 计算侧向向量 (Side / Right)
        # 通过 前方向量 叉乘 全局上向量 得到侧向向量
        # 假设鱼的模型朝向是+X，那么这里我们构建一个以+X为Forward的基底
        side = forward.cross(global_up)

        # 处理垂直死锁问题（当鱼直直向上或向下游时，Forward和Up平行，叉乘为0）
        if side.length() < 0.001:
            side = tdu.Vector(0, 0, 1) # 给一个临时的侧向向量

        side.normalize()

        # 3. 重新计算真实的物体上向量 (Recalculated Up)
        # 保证三个轴完全正交
        real_up = side.cross(forward)
        real_up.normalize()

        # 4. 构建旋转矩阵
        # 我们的基底向量是:
        # X轴 (Forward): forward
        # Y轴 (Up): real_up
        # Z轴 (Side): side

        mat = tdu.Matrix()
        mat[0, 0] = forward.x; mat[1, 0] = forward.y; mat[2, 0] = forward.z
        mat[0, 1] = real_up.x; mat[1, 1] = real_up.y; mat[2, 1] = real_up.z
        mat[0, 2] = side.x; mat[1, 2] = side.y; mat[2, 2] = side.z
        s, r, t = mat.decompose()
        out_rx[i] = r[0]
        out_ry[i] = r[1]
        out_rz[i] = r[2]
    return
