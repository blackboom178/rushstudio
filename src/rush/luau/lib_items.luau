
-- What a player bought stays on after they fall, and "Save progress" keeps it.
local BONUS = { Health = "RushBonusHealth", Speed = "RushBonusSpeed", Jump = "RushBonusJump" }

local function wearBonus(humanoid, kind, amount)
	if kind == "Health" then
		humanoid.MaxHealth += amount
		humanoid.Health = humanoid.MaxHealth
	elseif kind == "Speed" then
		humanoid.WalkSpeed += amount
	else
		humanoid.UseJumpPower = true
		humanoid.JumpPower += amount
	end
end

local function keepBonuses(player)
	if player:GetAttribute("RushBonusKept") then
		return
	end
	player:SetAttribute("RushBonusKept", true)
	player.CharacterAdded:Connect(function(character)
		local humanoid = character:WaitForChild("Humanoid", 5)
		task.wait()
		for kind, name in BONUS do
			local amount = player:GetAttribute(name) or 0
			if humanoid and amount ~= 0 then
				wearBonus(humanoid, kind, amount)
			end
		end
	end)
end

local function addBonus(player, humanoid, kind, amount)
	player:SetAttribute(BONUS[kind], (player:GetAttribute(BONUS[kind]) or 0) + amount)
	wearBonus(humanoid, kind, amount)
	keepBonuses(player)
end
