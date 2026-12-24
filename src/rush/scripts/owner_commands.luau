-- Owner commands: you type them in the chat.
--   /speed 50     /jump 100     /heal     /bring Name
-- Goes into ServerScriptService. Only the game's owner can use them, and the
-- user numbers you add below.
local Players = game:GetService("Players")
local RunService = game:GetService("RunService")

local ALLOWED = {} -- for example { 123456, 789 }

local function may(player)
	return RunService:IsStudio() or player.UserId == game.CreatorId and game.CreatorType == Enum.CreatorType.User or table.find(ALLOWED, player.UserId) ~= nil
end

local COMMANDS = {
	speed = function(humanoid, _, amount)
		humanoid.WalkSpeed = math.clamp(tonumber(amount) or 16, 0, 200)
	end,
	jump = function(humanoid, _, amount)
		humanoid.UseJumpPower = true
		humanoid.JumpPower = math.clamp(tonumber(amount) or 50, 0, 300)
	end,
	heal = function(humanoid)
		humanoid.Health = humanoid.MaxHealth
	end,
	bring = function(_, character, name)
		for _, other in Players:GetPlayers() do
			if name and other.Character and string.lower(string.sub(other.Name, 1, #name)) == string.lower(name) then
				other.Character:PivotTo(character:GetPivot() * CFrame.new(0, 0, -5))
			end
		end
	end,
}

local function watch(player)
	player.Chatted:Connect(function(message)
		local word, rest = string.match(message, "^/(%a+)%s*(.-)%s*$")
		local command = word and COMMANDS[string.lower(word)]
		local character = player.Character
		local humanoid = character and character:FindFirstChildOfClass("Humanoid")
		if command and humanoid and may(player) then
			command(humanoid, character, if rest ~= "" then rest else nil)
		end
	end)
end
Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	watch(player)
end
