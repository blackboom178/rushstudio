-- Knockouts: counts who beat whom.
-- Goes into ServerScriptService. A weapon has to say who used it: before it
-- hurts someone, it calls humanoid:SetAttribute("LastHitBy", player.UserId).
-- RushStudio's own weapons do that already.
local Players = game:GetService("Players")

local SCORE = "Knockouts"

local function scoreOf(player)
	local stats = player:FindFirstChild("leaderstats") or Instance.new("Folder")
	stats.Name = "leaderstats"
	stats.Parent = player
	local score = stats:FindFirstChild(SCORE) or Instance.new("IntValue")
	score.Name = SCORE
	score.Parent = stats
	return score
end

local function watch(player)
	scoreOf(player)
	local function spawned(character)
		local humanoid = character:WaitForChild("Humanoid", 10)
		if humanoid then
			humanoid.Died:Once(function()
				local winner = Players:GetPlayerByUserId(humanoid:GetAttribute("LastHitBy") or 0)
				if winner and winner ~= player then
					scoreOf(winner).Value += 1
				end
			end)
		end
	end
	player.CharacterAdded:Connect(spawned)
	if player.Character then
		spawned(player.Character)
	end
end

Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	task.spawn(watch, player)
end
