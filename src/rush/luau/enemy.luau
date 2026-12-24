-- The figure on the pad is only there while you build.
local preview = part:FindFirstChild("Preview")
if preview then
	preview:Destroy()
end

local folder = Instance.new("Folder")
folder.Name = "Enemies"
folder.Parent = part.Parent or workspace

local function spawnOne()
	if not part:IsDescendantOf(workspace) then
		return
	end
	runEnemy(setting("Kind", "Slime"), spotAround(setting("Area", 12)), {
		Size = setting("Size", 1),
		Health = setting("Health", 60),
		Damage = setting("Damage", 10),
		Speed = setting("Speed", 11),
		Sight = setting("Sight", 45),
		Cooldown = 1,
		Reward = setting("Reward", 5),
		Stat = setting("Stat", "Coins"),
		CountStat = setting("CountStat", "Defeated"),
		Folder = folder,
	}, function()
		local again = setting("RespawnTime", 8)
		if again > 0 then
			task.wait(again)
			spawnOne()
		end
	end)
end

for _ = 1, math.floor(setting("Count", 2)) do
	spawnOne()
	task.wait(0.2)
end
