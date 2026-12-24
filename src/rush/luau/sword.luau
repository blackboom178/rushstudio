-- A simple sword: tap to swing. The server checks what is in reach.
local Players = game:GetService("Players")
local tool = script.Parent
local ready = true

local function setting(name, default)
	local v = tool:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds

tool.Activated:Connect(function()
	local character = tool.Parent
	local root = character and character:FindFirstChild("HumanoidRootPart")
	local player = Players:GetPlayerFromCharacter(character)
	if not ready or not root or not player then
		return
	end
	ready = false
	playSound("Swing", root)
	local slimes = workspace:FindFirstChild("Slimes")
	for _, slime in if slimes then slimes:GetChildren() else {} do
		local offset = slime.Position - root.Position
		if offset.Magnitude < (tool:GetAttribute("Reach") or 11) and root.CFrame.LookVector:Dot(offset.Unit) > 0.1 then
			local health = slime:GetAttribute("Health") - (tool:GetAttribute("Damage") or 30)
			slime:SetAttribute("Health", health)
			slime.Position += Vector3.new(offset.X, 0, offset.Z).Unit * 4
			if health <= 0 then
				local stats = player:FindFirstChild("leaderstats")
				if stats and stats:FindFirstChild("Slimes") then
					stats.Slimes.Value += 1
				end
			end
		end
	end
	task.wait(tool:GetAttribute("Cooldown") or 0.45)
	ready = true
end)
