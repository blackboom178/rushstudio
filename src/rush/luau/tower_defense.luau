-- Tower Defense (RushStudio template)
-- Enemies walk the road to the castle. Stand by a stone pad to build a tower.
-- Move the numbered points in Defense > Path to change the road they take, and
-- change prices and strength in the Attributes of ReplicatedStorage > Towers.
--@base
local part = workspace:WaitForChild("Defense"):WaitForChild("Gate")
--@sounds
--@enemy
--@weapon
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local map = workspace.Defense
local designs = ReplicatedStorage:WaitForChild("Towers")
local remotes = ReplicatedStorage:WaitForChild("DefenseRemotes")
local pads = map:WaitForChild("Pads"):GetChildren()

local points = {}
for _, p in map:WaitForChild("Path"):GetChildren() do
	table.insert(points, p)
end
table.sort(points, function(a, b)
	return (tonumber(a.Name) or 0) < (tonumber(b.Name) or 0)
end)

local folder = Instance.new("Folder")
folder.Name = "Enemies"
folder.Parent = workspace
local built = Instance.new("Folder")
built.Name = "Built"
built.Parent = workspace

local alive = {} -- every enemy on the road
local towers = {} -- pad = { model, kind, level, spent, nextShot }
local wave, running, base = 0, false, 0

-- Everyone earns for every enemy, so friends help instead of racing.
local function pay(amount)
	for _, player in Players:GetPlayers() do
		leaderstat(player, "Coins", 0).Value += amount
	end
end

local function show(message)
	workspace:SetAttribute("Wave", wave)
	workspace:SetAttribute("Waves", setting("Waves", 10))
	workspace:SetAttribute("Base", base)
	workspace:SetAttribute("BaseMax", setting("BaseHealth", 20))
	workspace:SetAttribute("Running", running)
	if message then
		workspace:SetAttribute("Message", message)
	end
end

-- Players walk through the enemies instead of blocking the road.
pcall(function()
	PhysicsService:RegisterCollisionGroup("RushHeroes")
end)
pcall(function()
	PhysicsService:CollisionGroupSetCollidable("RushHeroes", "RushEnemies", false)
end)

local function arrived(player, character)
	for _, p in character:GetDescendants() do
		if p:IsA("BasePart") then
			p.CollisionGroup = "RushHeroes"
		end
	end
	player:WaitForChild("Backpack", 5)
	giveWeapon(player, "Sword", setting("SwordDamage", 18), RANGE.Sword)
end

local function join(player)
	leaderstat(player, "Coins", setting("StartCoins", 150))
	leaderstat(player, "Wins", 0)
	player.CharacterAdded:Connect(function(character)
		character:WaitForChild("Humanoid", 5)
		task.wait(0.2)
		arrived(player, character)
	end)
	if player.Character then
		arrived(player, player.Character)
	end
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	task.spawn(join, player)
end

-- ── Enemies ──────────────────────────────────────────────────────────────────

local KINDS = {
	Slime = { health = 34, speed = 9, coins = 6, hurt = 1 },
	Zombie = { health = 62, speed = 10, coins = 9, hurt = 1 },
	Ghost = { health = 44, speed = 15, coins = 10, hurt = 1 },
	Robot = { health = 150, speed = 8, coins = 16, hurt = 2 },
	Boss = { health = 760, speed = 6.5, coins = 90, hurt = 8, look = "Robot", size = 2.1 },
}

local function send(kind)
	local info = KINDS[kind]
	local size = info.size or 1
	local health = info.health * setting("EnemyHealth", 1) * 1.17 ^ (wave - 1)
	local model, humanoid, root = makeEnemy(info.look or kind, points[1].Position, size, health, info.speed)
	model:SetAttribute("BodyHeight", model.Body.Size.Y)
	model.Parent = folder
	pcall(function()
		root:SetNetworkOwner(nil)
	end)
	local enemy = { model = model, humanoid = humanoid, root = root, info = info, goal = 2, step = 0, size = size, slow = 0, over = false, trip = 0 }
	alive[enemy] = true
	humanoid.Died:Connect(function()
		if enemy.over then
			return
		end
		enemy.over = true
		alive[enemy] = nil
		playSound("Pop", root)
		pay(math.floor(info.coins * setting("Reward", 1)))
		root.Anchored = true
		for _, p in model:GetDescendants() do
			if p:IsA("BasePart") and p ~= root then
				TweenService:Create(p, TweenInfo.new(0.3), { Transparency = 1, Size = p.Size * 0.2 }):Play()
			end
		end
		game:GetService("Debris"):AddItem(model, 1.2)
	end)
	humanoid:MoveTo(points[2].Position)
end

local function flat(v)
	return Vector3.new(v.X, 0, v.Z)
end

local function walk(enemy)
	local root, humanoid = enemy.root, enemy.humanoid
	if not root.Parent or root.Position.Y < points[1].Position.Y - 60 then
		enemy.over = true
		alive[enemy] = nil
		enemy.model:Destroy()
		return
	end
	local goal = points[enemy.goal]
	local left = flat(goal.Position - root.Position)
	if left.Magnitude < 3 then
		enemy.goal += 1
		if not points[enemy.goal] then
			-- Reached the castle.
			enemy.over = true
			alive[enemy] = nil
			enemy.model:Destroy()
			base = math.max(0, base - enemy.info.hurt)
			playSound("Smash", part)
			show()
			return
		end
		goal = points[enemy.goal]
	end
	-- How far along the road it is: towers shoot whoever is furthest.
	enemy.trip = enemy.goal * 1000 - left.Magnitude
	humanoid.WalkSpeed = enemy.info.speed * (if os.clock() < enemy.slow then 0.5 else 1)
	humanoid:MoveTo(goal.Position)
	enemy.step += 1
	animate(enemy.model, root, enemy.size, enemy.step)
end

-- ── Towers ───────────────────────────────────────────────────────────────────

local function stats(kind, level)
	local design = designs[kind]
	return design:GetAttribute("Damage") * (1 + 0.8 * (level - 1)), design:GetAttribute("Range") * (1 + 0.12 * (level - 1)), design:GetAttribute("Seconds") * 0.9 ^ (level - 1)
end

local function upgradePrice(tower)
	return math.floor(designs[tower.kind]:GetAttribute("Price") * 0.8 * tower.level)
end

local function mark(pad, tower)
	pad:SetAttribute("Tower", if tower then tower.kind else "")
	pad:SetAttribute("Level", if tower then tower.level else 0)
	pad:SetAttribute("Upgrade", if tower and tower.level < 3 then upgradePrice(tower) else 0)
	pad:SetAttribute("Sell", if tower then math.floor(tower.spent * 0.6) else 0)
	pad:SetAttribute("Range", if tower then select(2, stats(tower.kind, tower.level)) else 0)
end

local function top(pad)
	return pad.Position + Vector3.new(0, pad.Size.X / 2, 0) -- the pad is a cylinder on its side
end

local function build(pad, kind)
	local model = designs[kind]:Clone()
	model.PrimaryPart = model:WaitForChild("Root")
	model:PivotTo(CFrame.new(top(pad)))
	model.Parent = built
	towers[pad] = { model = model, kind = kind, level = 1, spent = designs[kind]:GetAttribute("Price"), nextShot = 0, head = model:FindFirstChild("Head"), root = model.Root }
	mark(pad, towers[pad])
end

local function shoot(tower)
	local damage, range, seconds = stats(tower.kind, tower.level)
	local from = tower.root.Position + Vector3.new(0, tower.model:GetAttribute("Muzzle") or 9, 0)
	local best, trip = nil, -1
	for enemy in alive do
		if enemy.trip > trip and flat(enemy.root.Position - from).Magnitude < range then
			best, trip = enemy, enemy.trip
		end
	end
	if not best then
		return
	end
	tower.nextShot = os.clock() + seconds
	local goal = best.root.Position
	if tower.head then
		local way = flat(goal - from)
		if way.Magnitude > 0.5 then
			local pivot = tower.head:GetPivot().Position
			tower.head:PivotTo(CFrame.lookAlong(pivot, way.Unit))
		end
	end
	local line = CFrame.lookAt((from + goal) / 2, goal)
	local long = (goal - from).Magnitude
	if tower.kind == "Cannon" then
		playSound("Smash", tower.root)
		flash(Vector3.new(0.5, 0.5, long), line, Color3.fromRGB(255, 176, 92))
		flash(Vector3.one * 9, CFrame.new(goal), Color3.fromRGB(255, 142, 60), Enum.PartType.Ball)
		for enemy in alive do
			if (enemy.root.Position - goal).Magnitude < 9 then
				enemy.humanoid:TakeDamage(damage)
			end
		end
	elseif tower.kind == "Frost" then
		playSound("Boost", tower.root)
		flash(Vector3.new(0.45, 0.45, long), line, Color3.fromRGB(150, 226, 255))
		best.slow = os.clock() + 2.2
		best.humanoid:TakeDamage(damage)
	else
		playSound("Shoot", tower.root)
		flash(Vector3.new(0.18, 0.18, long), line, Color3.fromRGB(255, 240, 200))
		best.humanoid:TakeDamage(damage)
	end
end

local function near(player, pad)
	local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
	return root and flat(root.Position - pad.Position).Magnitude < 16
end

local begin = false
remotes.Do.OnServerEvent:Connect(function(player, what, pad, kind)
	if what == "Start" then
		begin = true
		return
	end
	-- The prices and the distance are checked here, never on the phone.
	if typeof(pad) ~= "Instance" or not table.find(pads, pad) or not near(player, pad) then
		return
	end
	local coins, tower = leaderstat(player, "Coins", 0), towers[pad]
	if what == "Build" and not tower and type(kind) == "string" and designs:FindFirstChild(kind) then
		local price = designs[kind]:GetAttribute("Price")
		if coins.Value < price then
			remotes.Say:FireClient(player, "You need " .. (price - coins.Value) .. " more coins")
			return
		end
		coins.Value -= price
		build(pad, kind)
		playSound("Buy", pad)
	elseif what == "Upgrade" and tower and tower.level < 3 then
		local price = upgradePrice(tower)
		if coins.Value < price then
			remotes.Say:FireClient(player, "You need " .. (price - coins.Value) .. " more coins")
			return
		end
		coins.Value -= price
		tower.level += 1
		tower.spent += price
		for _, p in tower.model:GetDescendants() do
			if p.Name == "Gold" .. tower.level then
				p.Transparency = 0
			end
		end
		mark(pad, tower)
		playSound("Checkpoint", pad)
	elseif what == "Sell" and tower then
		coins.Value += math.floor(tower.spent * 0.6)
		tower.model:Destroy()
		towers[pad] = nil
		mark(pad, nil)
		playSound("Coin", pad)
	end
end)

-- ── The game ─────────────────────────────────────────────────────────────────

local function line(n)
	-- Which enemies come in wave `n`, in order.
	local list = {}
	for i = 1, 5 + n * 2 do
		local kind = "Slime"
		if n >= 7 and i % 4 == 0 then
			kind = "Robot"
		elseif n >= 5 and i % 3 == 0 then
			kind = "Ghost"
		elseif n >= 3 and i % 2 == 0 then
			kind = "Zombie"
		end
		table.insert(list, kind)
	end
	if n % 5 == 0 then
		table.insert(list, "Boss")
	end
	return list
end

task.spawn(function()
	while true do
		task.wait(0.12)
		for enemy in alive do
			walk(enemy)
		end
		for _, tower in towers do
			if os.clock() > tower.nextShot then
				shoot(tower)
			end
		end
	end
end)

local function fresh()
	for pad, tower in towers do
		tower.model:Destroy()
		mark(pad, nil)
	end
	towers = {}
	for _, pad in pads do
		mark(pad, nil)
	end
	base, wave, running = setting("BaseHealth", 20), 0, false
	for _, player in Players:GetPlayers() do
		leaderstat(player, "Coins", 0).Value = setting("StartCoins", 150)
	end
	show("Stand by a stone pad and build your first tower")
end

fresh()
while true do
	-- A break to build in. Anyone can start sooner.
	begin = false
	local rest = if wave == 0 then setting("FirstBreak", 45) else setting("Break", 15)
	for second = rest, 1, -1 do
		workspace:SetAttribute("NextIn", second)
		for _ = 1, 10 do
			task.wait(0.1)
			if begin then
				break
			end
		end
		if begin then
			break
		end
	end
	workspace:SetAttribute("NextIn", 0)
	wave += 1
	running = true
	show(if wave % 5 == 0 then "Wave " .. wave .. ": a boss is coming!" else "Wave " .. wave .. " is coming")
	playSound("Checkpoint")
	for _, kind in line(wave) do
		send(kind)
		task.wait(setting("Gap", 1.1))
		if base <= 0 then
			break
		end
	end
	repeat
		task.wait(0.2)
	until base <= 0 or next(alive) == nil
	running = false
	if base <= 0 then
		for enemy in alive do
			enemy.over = true
			enemy.model:Destroy()
		end
		alive = {}
		show("The castle fell in wave " .. wave .. ". Try again!")
		playSound("Hurt")
		task.wait(6)
		fresh()
	elseif wave >= setting("Waves", 10) then
		show("You saved the castle!")
		playSound("Win")
		for _, player in Players:GetPlayers() do
			leaderstat(player, "Wins", 0).Value += 1
		end
		task.wait(8)
		fresh()
	else
		pay(setting("WaveBonus", 30))
		show("Wave " .. wave .. " cleared")
	end
end
