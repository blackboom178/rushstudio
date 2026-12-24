local folder = Instance.new("Folder")
folder.Name = "Enemies"
folder.Parent = part.Parent or workspace

-- The sign over the part.
local gui = Instance.new("BillboardGui")
gui.Size = UDim2.new(12, 0, 2.2, 0)
gui.StudsOffset = Vector3.new(0, 7, 0)
gui.MaxDistance = 160
gui.LightInfluence = 0
local words = Instance.new("TextLabel")
words.Size = UDim2.fromScale(1, 1)
words.BackgroundColor3 = Color3.fromRGB(18, 20, 28)
words.BackgroundTransparency = 0.12
words.BorderSizePixel = 0
words.TextColor3 = Color3.new(1, 1, 1)
words.TextScaled = true
words.Font = Enum.Font.GothamBold
words.Parent = gui
gui.Parent = part

local fighting = false
local ready = "Step here to start the fight"
words.Text = ready

local function fight()
	fighting = true
	local waves = math.floor(setting("Waves", 3))
	for wave = 1, waves do
		words.Text = "Wave " .. wave .. " of " .. waves .. " is coming"
		playSound("Checkpoint")
		task.wait(setting("Rest", 3))
		local boss = wave == waves and setting("Boss", true)
		local count = math.floor(setting("PerWave", 3)) + wave - 1
		local left = count + if boss then 1 else 0
		local function show()
			words.Text = "Wave " .. wave .. " of " .. waves .. ": " .. left .. " left"
		end
		show()
		for i = 1, left do
			local big = boss and i == 1
			runEnemy(setting("Kind", "Zombie"), spotAround(setting("Area", 24)), {
				Size = if big then 2 else 1,
				Health = setting("Health", 50) * if big then 5 else 1 + 0.2 * (wave - 1),
				Damage = setting("Damage", 10) * if big then 2 else 1,
				Speed = setting("Speed", 11) * if big then 0.8 else 1,
				Sight = 400,
				Cooldown = 1,
				Reward = setting("Reward", 5) * if big then 5 else 1,
				Stat = setting("Stat", "Coins"),
				CountStat = setting("CountStat", "Defeated"),
				Folder = folder,
			}, function()
				left -= 1
				show()
			end)
			task.wait(0.4)
		end
		repeat
			task.wait(0.3)
		until left <= 0
	end
	words.Text = "You won!"
	playSound("Win")
	for _, player in Players:GetPlayers() do
		leaderstat(player, "Wins", 0).Value += 1
	end
	task.wait(5)
	words.Text = ready
	fighting = false
end

part.Touched:Connect(function(hit)
	if not fighting and playerFromHit(hit) then
		fight()
	end
end)
