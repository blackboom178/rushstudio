-- Battle Arena screen: the clock, your points and what is going on.
local player = game:GetService("Players").LocalPlayer
local gui = script.Parent
local top, message = gui:WaitForChild("Top"), gui:WaitForChild("Message")
local clock, points = top:WaitForChild("Clock"), top:WaitForChild("Points")

local function say()
	message.Text = workspace:GetAttribute("Message") or ""
	message.Visible = message.Text ~= ""
	local mine = workspace:GetAttribute("MessageAt")
	task.wait(3.5)
	if mine == workspace:GetAttribute("MessageAt") then
		message.Visible = false
	end
end
workspace:GetAttributeChangedSignal("MessageAt"):Connect(say)
task.spawn(say)

while true do
	local left = workspace:GetAttribute("TimeLeft") or 0
	if workspace:GetAttribute("Fighting") then
		clock.Text = string.format("%d:%02d", left // 60, left % 60)
	else
		clock.Text = "Next round in " .. left
	end
	local stats = player:FindFirstChild("leaderstats")
	local mine = stats and stats:FindFirstChild("Points")
	points.Text = (if mine then mine.Value else 0) .. " of " .. (workspace:GetAttribute("Goal") or 10) .. " points"
	task.wait(0.2)
end
