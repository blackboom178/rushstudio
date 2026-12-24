-- When pressed: a button that floats over a part when a player is near.
-- Goes inside a part.
local part = script.Parent

local prompt = Instance.new("ProximityPrompt")
prompt.ActionText = "Press"
prompt.ObjectText = part.Name
prompt.HoldDuration = 0
prompt.MaxActivationDistance = 10
prompt.Parent = part

prompt.Triggered:Connect(function(player)
	-- ↓ What should happen? Change this.
	print(player.Name .. " pressed " .. part.Name)
	part.Transparency = if part.Transparency > 0 then 0 else 0.6
	-- ↑
end)
