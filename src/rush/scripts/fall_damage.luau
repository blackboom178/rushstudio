-- Fall damage: landing hard hurts.
-- Goes into ServerScriptService.
local Players = game:GetService("Players")

local SAFE = 24 -- studs anyone can fall
local HURT = 2.5 -- health for each stud after that

local function spawned(character)
	local humanoid = character:WaitForChild("Humanoid", 10)
	local root = character:WaitForChild("HumanoidRootPart", 10)
	if not humanoid or not root then
		return
	end
	local top = root.Position.Y
	while character.Parent and humanoid.Health > 0 do
		task.wait(0.05)
		local y = root.Position.Y
		if humanoid.FloorMaterial == Enum.Material.Air then
			top = math.max(top, y)
		else
			local fell = top - y
			if fell > SAFE then
				humanoid:TakeDamage((fell - SAFE) * HURT)
			end
			top = y
		end
	end
end

local function watch(player)
	player.CharacterAdded:Connect(spawned)
	if player.Character then
		spawned(player.Character)
	end
end
Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	task.spawn(watch, player)
end
