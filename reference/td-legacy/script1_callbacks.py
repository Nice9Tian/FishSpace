"""
Script CHOP Callbacks

me - this DAT

scriptOp - the OP which is cooking
"""

# press 'Setup Parameters' in the OP to call this function to re-create the
# parameters.

def onCook(scriptOp: scriptCHOP):
	"""
	Called when the Script CHOP needs to cook.
	"""
	scriptOp.clear()
	my_chan = scriptOp.appendChan('result')
	tar = scriptOp.inputs[0][0]
	r = 0
	if tar > 3000:
		r = 1
	elif tar > 1000:
		r = 0.85
	elif tar > 500:
		r = 0.65
	elif tar > 400:
		r = 0.55
	elif tar > 300:
		r = 0.2

	my_chan[0] = r
	return
