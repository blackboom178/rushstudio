-- The Manor's screen: what to do next, and a red edge when it is close.
local player = game:GetService("Players").LocalPlayer
local gui = script.Parent
local goal, message = gui:WaitForChild("Goal"), gui:WaitForChild("Message")
local edges = gui:WaitForChild("Edges"):GetChildren()

local function say()
	message.Text = workspace:GetAttribute("Message") or ""
	message.TextTransparency = 0
	message.TextStrokeTransparency = 0.5
	local mine = workspace:GetAttribute("MessageAt")
	task.wait(3.5)
	if mine == workspace:GetAttribute("MessageAt") then
		for i = 1, 10 do
			message.TextTransparency = i / 10
			message.TextStrokeTransparency = 0.5 + i / 20
			task.wait(0.05)
		end
	end
end
workspace:GetAttributeChangedSignal("MessageAt"):Connect(say)
task.spawn(say)

local beat = 0
while true do
	local dt = task.wait(0.05)
	local keys, needed = workspace:GetAttribute("Keys") or 0, workspace:GetAttribute("KeysNeeded") or 5
	if workspace:GetAttribute("GateOpen") then
		goal.Text = "The gate is open. Run!"
	elseif keys >= needed then
		goal.Text = "Unlock the gate"
	else
		goal.Text = "Keys " .. keys .. " of " .. needed
	end
	-- The closer it is, the faster the heart beats.
	local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
	local watcher = workspace:FindFirstChild("Watcher")
	local body = watcher and watcher:FindFirstChild("HumanoidRootPart")
	local fear = 0
	if root and body then
		fear = math.clamp(1 - (root.Position - body.Position).Magnitude / 55, 0, 1)
		if workspace:GetAttribute("Hunting") == player.UserId then
			fear = math.max(fear, 0.7)
		end
	end
	beat += dt * (3 + fear * 8)
	local strength = fear * (0.55 + 0.45 * math.max(0, math.sin(beat)))
	for _, edge in edges do
		if edge:IsA("GuiObject") then
			edge.BackgroundTransparency = 1 - strength * 0.75
		end
	end
end
