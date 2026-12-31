"""
Script CHOP Callbacks

me - this DAT

scriptOp - the OP which is cooking
"""



def onCook(scriptOp):
    scriptOp.clear()

    # 获取输入 (假设输入0是origin, 输入1是size)
    origin = scriptOp.inputs[0]
    size = scriptOp.inputs[1]

    # 确保有足够的通道
    if origin.numChans >= 3 and size.numChans >= 3:
        # 定义通道名称映射 (假设输入顺序对应 x,y,z)
        names = ['x', 'y', 'z']

        for i in range(3):
            # 获取当前轴的 origin 和 size 值
            p = origin[i].eval()
            s = size[i].eval()

            # 计算 Min 和 Max
            scriptOp.appendChan(f'min_{names[i]}').vals = [p - s * 0.5]
            scriptOp.appendChan(f'max_{names[i]}').vals = [p + s * 0.5]
