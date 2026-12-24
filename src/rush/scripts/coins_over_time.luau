-- Coins over time: everyone earns while they play.
-- Goes into ServerScriptService. Needs a score with this name (Leaderboard makes one).
local Players = game:GetService("Players")

local SCORE = "Coins"
local AMOUNT = 1
local EVERY = 5 -- seconds

while true do
	task.wait(EVERY)
	for _, player in Players:GetPlayers() do
		local stats = player:FindFirstChild("leaderstats")
		local score = stats and stats:FindFirstChild(SCORE)
		if score then
			score.Value += AMOUNT
		end
	end
end
