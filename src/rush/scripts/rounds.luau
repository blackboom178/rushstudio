-- Rounds: wait for players, play for a while, name the winner, start again.
-- Goes into ServerScriptService. Everyone who is still alive at the end wins.
-- Name a part "RoundStart" to send players there when a round begins.
local Players = game:GetService("Players")

local NEEDED = 1 -- players before a round starts
local BREAK = 8 -- seconds between rounds
local LENGTH = 60 -- seconds a round lasts

-- Other scripts and screens can read workspace's attribute "Round".
local function say(words)
	workspace:SetAttribute("Round", words)
end

local function alive(list)
	local left = {}
	for _, player in list do
		local humanoid = player.Character and player.Character:FindFirstChildOfClass("Humanoid")
		if player.Parent and humanoid and humanoid.Health > 0 then
			table.insert(left, player)
		end
	end
	return left
end

while true do
	while #Players:GetPlayers() < NEEDED do
		say("Waiting for players")
		task.wait(1)
	end
	for left = BREAK, 1, -1 do
		say("Next round in " .. left)
		task.wait(1)
	end

	local playing = alive(Players:GetPlayers())
	local start = workspace:FindFirstChild("RoundStart", true)
	for i, player in playing do
		if start then
			player.Character:PivotTo(start.CFrame + Vector3.new((i % 5) * 3 - 6, start.Size.Y / 2 + 3, (i // 5) * 3))
		end
		player.Character:FindFirstChildOfClass("Humanoid").Died:Once(function()
			playing[table.find(playing, player) or 0] = nil
		end)
	end

	local many = #playing
	for left = LENGTH, 1, -1 do
		say("Time left: " .. left)
		task.wait(1)
		local now = {}
		for _, player in playing do
			table.insert(now, player)
		end
		if #alive(now) == 0 or (many > 1 and #alive(now) == 1) then
			break
		end
	end

	local names = {}
	local still = {}
	for _, player in playing do
		table.insert(still, player)
	end
	for _, player in alive(still) do
		table.insert(names, player.DisplayName)
	end
	say(if #names > 0 then table.concat(names, ", ") .. " won!" else "Nobody won")
	task.wait(5)
end
