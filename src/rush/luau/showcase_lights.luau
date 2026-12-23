-- Touch the sundial to change the time of day for everyone.
local Lighting = game:GetService("Lighting")
local TweenService = game:GetService("TweenService")
local dial = script.Parent
local times = { 17.4, 20.5, 6.6, 12 }
local index = 1
local busy = false

local function setLamps(on)
	for _, item in workspace:GetDescendants() do
		if item:IsA("PointLight") and item:GetAttribute("Lamp") then
			item.Enabled = on
		end
	end
end

local prompt = Instance.new("ProximityPrompt")
prompt.ActionText = "Change time of day"
prompt.ObjectText = "Sundial"
prompt.Parent = dial
prompt.Triggered:Connect(function()
	if busy then
		return
	end
	busy = true
	index = index % #times + 1
	local tween = TweenService:Create(Lighting, TweenInfo.new(2.5, Enum.EasingStyle.Sine), { ClockTime = times[index] })
	tween:Play()
	task.wait(2.5)
	setLamps(times[index] > 18 or times[index] < 7)
	busy = false
end)
