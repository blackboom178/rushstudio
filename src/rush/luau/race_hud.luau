-- Shows the lap messages the race script sends.
local player = game:GetService("Players").LocalPlayer
local label = script.Parent:WaitForChild("Message")
local shown = 0

local function show()
	local text = player:GetAttribute("RaceMessage")
	if not text then
		return
	end
	shown += 1
	local mine = shown
	label.Text = text
	label.Visible = true
	task.wait(2.5)
	if mine == shown then
		label.Visible = false
	end
end

player:GetAttributeChangedSignal("RaceMessageAt"):Connect(show)
