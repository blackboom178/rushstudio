-- Tap to switch the flashlight on and off.
local tool = script.Parent
local light = tool:WaitForChild("Lens"):WaitForChild("Beam")
tool.Activated:Connect(function()
	light.Enabled = not light.Enabled
	local click = Instance.new("Sound")
	click.SoundId = "rbxasset://sounds/switch.mp3"
	click.Volume = 0.5
	click.Parent = tool.Lens
	click:Play()
	game:GetService("Debris"):AddItem(click, 2)
end)
