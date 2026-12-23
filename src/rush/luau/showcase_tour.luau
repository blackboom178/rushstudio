-- Camera tour (runs on each player's own device)
-- Tap Tour to fly past the camera points in Workspace.Tour, in name order.
-- Move or add parts there to change the flight.

local TweenService = game:GetService("TweenService")
local camera = workspace.CurrentCamera
local gui = script.Parent
local button = gui:WaitForChild("TourButton")
local touring = false

local function points()
	local list = workspace:WaitForChild("Tour"):GetChildren()
	table.sort(list, function(a, b)
		return a.Name < b.Name
	end)
	return list
end

local function stop()
	touring = false
	button.Text = "Tour"
	camera.CameraType = Enum.CameraType.Custom
end

button.Activated:Connect(function()
	if touring then
		stop()
		return
	end
	touring = true
	button.Text = "Stop tour"
	camera.CameraType = Enum.CameraType.Scriptable
	local list = points()
	camera.CFrame = list[1].CFrame
	for i = 2, #list do
		if not touring then
			return
		end
		local seconds = list[i]:GetAttribute("Seconds") or 5
		local tween = TweenService:Create(camera, TweenInfo.new(seconds, Enum.EasingStyle.Sine, Enum.EasingDirection.InOut), { CFrame = list[i].CFrame })
		tween:Play()
		local t = 0
		while t < seconds and touring do
			t += task.wait()
		end
		if not touring then
			tween:Cancel()
			return
		end
	end
	stop()
end)
