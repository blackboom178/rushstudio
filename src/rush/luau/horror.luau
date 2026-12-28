-- The Manor (RushStudio horror template)
-- Find the keys, open the gate, get out. Something walks the house.
-- It sees you only when nothing is in between. Break its line of sight, or
-- step into a wardrobe. Settings are this script's Attributes.
--@base
local manor = workspace:WaitForChild("Manor")
local part = manor:WaitForChild("Gate"):WaitForChild("Lock")
--@sounds
--@enemy
local ServerStorage = game:GetService("ServerStorage")

-- The Watcher: tall, thin, a pale face. { name, size, offset, color, neon }
local COAT, PALE = Color3.fromRGB(20, 20, 26), Color3.fromRGB(226, 220, 204)
LOOKS.Watcher = {
	{ "Body", Vector3.new(1.9, 4.6, 1.1), Vector3.new(0, 1.7, 0), COAT },
	{ "Skirt", Vector3.new(2.4, 2.4, 1.5), Vector3.new(0, -0.9, 0), COAT },
	{ "Shoulders", Vector3.new(3, 0.8, 1.2), Vector3.new(0, 4, 0), COAT },
	{ "Neck", Vector3.new(0.5, 0.9, 0.5), Vector3.new(0, 4.8, 0), PALE },
	{ "Head", Vector3.new(1.3, 1.9, 1.3), Vector3.new(0, 5.9, -0.1), PALE },
	{ "Hair", Vector3.new(1.5, 1.2, 1.3), Vector3.new(0, 6.5, 0.15), COAT },
	{ "EyeL", Vector3.new(0.3, 0.4, 0.1), Vector3.new(-0.3, 6, -0.78), Color3.fromRGB(255, 52, 40), true },
	{ "EyeR", Vector3.new(0.3, 0.4, 0.1), Vector3.new(0.3, 6, -0.78), Color3.fromRGB(255, 52, 40), true },
	{ "Mouth", Vector3.new(0.6, 0.55, 0.1), Vector3.new(0, 5.35, -0.76), INK },
	{ "ArmL", Vector3.new(0.6, 5, 0.6), Vector3.new(-1.7, 1.6, -0.2), COAT },
	{ "ArmR", Vector3.new(0.6, 5, 0.6), Vector3.new(1.7, 1.6, -0.2), COAT },
	{ "HandL", Vector3.new(0.7, 1.3, 0.4), Vector3.new(-1.7, -1.4, -0.4), PALE },
	{ "HandR", Vector3.new(0.7, 1.3, 0.4), Vector3.new(1.7, -1.4, -0.4), PALE },
	{ "LegL", Vector3.new(0.7, 2, 0.7), Vector3.new(-0.6, -1.6, 0), COAT },
	{ "LegR", Vector3.new(0.7, 2, 0.7), Vector3.new(0.6, -1.6, 0), COAT },
}

local found, open = 0, false
local needed = math.min(setting("Keys", 5), #manor:WaitForChild("KeySpots"):GetChildren())

local function show(message)
	workspace:SetAttribute("Keys", found)
	workspace:SetAttribute("KeysNeeded", needed)
	workspace:SetAttribute("GateOpen", open)
	if message then
		workspace:SetAttribute("Message", message)
		workspace:SetAttribute("MessageAt", os.clock())
	end
end

-- ── Players ──────────────────────────────────────────────────────────────────

local function arrived(player, character)
	player:SetAttribute("Hidden", false)
	local humanoid = character:WaitForChild("Humanoid", 5)
	local bag = player:WaitForChild("Backpack", 5)
	local torch = bag and bag:WaitForChild("Flashlight", 5)
	if humanoid and torch then
		task.wait(0.2)
		humanoid:EquipTool(torch)
	end
end

local function join(player)
	leaderstat(player, "Escapes", 0)
	leaderstat(player, "Keys", 0)
	player.CharacterAdded:Connect(function(character)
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

-- ── Wardrobes ────────────────────────────────────────────────────────────────

local monster, monsterRoot = nil, nil
for _, wardrobe in manor:WaitForChild("Wardrobes"):GetChildren() do
	local inside = wardrobe:WaitForChild("Inside")
	local prompt = Instance.new("ProximityPrompt")
	prompt.ObjectText = "Wardrobe"
	prompt.ActionText = "Hide"
	prompt.HoldDuration = 0.2
	prompt.MaxActivationDistance = 9
	prompt.RequiresLineOfSight = false
	prompt.Parent = inside
	local guest = nil
	local function leave()
		local player = guest
		guest = nil
		prompt.ActionText = "Hide"
		if not player then
			return
		end
		player:SetAttribute("Hidden", false)
		local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
		if root then
			root.Anchored = false
			root.CFrame = inside.CFrame * CFrame.new(0, 0, -5)
		end
	end
	prompt.Triggered:Connect(function(player)
		if guest then
			if guest == player or not guest.Parent then
				leave()
			end
			return
		end
		local character = player.Character
		local root = character and character:FindFirstChild("HumanoidRootPart")
		if not root then
			return
		end
		guest = player
		prompt.ActionText = "Step out"
		playSound("Click", inside)
		root.CFrame = inside.CFrame
		root.Anchored = true
		player:SetAttribute("Hidden", true)
		character:WaitForChild("Humanoid").Died:Once(function()
			if guest == player then
				guest = nil
				prompt.ActionText = "Hide"
			end
		end)
	end)
	Players.PlayerRemoving:Connect(function(player)
		if guest == player then
			guest = nil
			prompt.ActionText = "Hide"
		end
	end)
end

-- ── Keys and the gate ────────────────────────────────────────────────────────

local keys = Instance.new("Folder")
keys.Name = "Keys"
keys.Parent = workspace

local function hideKeys()
	keys:ClearAllChildren()
	local spots = manor.KeySpots:GetChildren()
	for i = #spots, 2, -1 do
		local j = math.random(i)
		spots[i], spots[j] = spots[j], spots[i]
	end
	for i = 1, needed do
		local key = ServerStorage:WaitForChild("Key"):Clone()
		key.PrimaryPart = key:WaitForChild("Bow")
		key:PivotTo(CFrame.new(spots[i].Position) * CFrame.Angles(0, math.random() * 6, 0))
		local prompt = Instance.new("ProximityPrompt")
		prompt.ObjectText = "Old key"
		prompt.ActionText = "Take"
		prompt.HoldDuration = 0.35
		prompt.MaxActivationDistance = 9
		prompt.RequiresLineOfSight = false
		prompt.Parent = key.PrimaryPart
		prompt.Triggered:Connect(function(player)
			if not key.Parent then
				return
			end
			key:Destroy()
			found += 1
			leaderstat(player, "Keys", 0).Value += 1
			playSound("Coin", player.Character and player.Character:FindFirstChild("HumanoidRootPart"))
			show(if found < needed then "Key " .. found .. " of " .. needed else "That's all of them. Run to the gate!")
		end)
		key.Parent = keys
	end
end

local doors = {}
for _, door in { manor.Gate:WaitForChild("Left"), manor.Gate:WaitForChild("Right") } do
	doors[door] = door:GetPivot()
end
local lock = Instance.new("ProximityPrompt")
lock.ObjectText = "Gate"
lock.ActionText = "Unlock"
lock.HoldDuration = 1
lock.MaxActivationDistance = 11
lock.RequiresLineOfSight = false
lock.Parent = part

local function swing(way)
	-- Both halves turn on their outer edge.
	for step = 1, 20 do
		local a = math.rad(100) * step / 20
		if not way then
			a = 0
		end
		for door, shut in doors do
			local side = if door.Name == "Left" then -1 else 1
			local hinge = shut * CFrame.new(side * setting("GateHalf", 4.5), 0, 0)
			door:PivotTo(hinge * CFrame.Angles(0, side * a, 0) * CFrame.new(-side * setting("GateHalf", 4.5), 0, 0))
		end
		if not way then
			return
		end
		task.wait(0.05)
	end
end

local restart = false
lock.Triggered:Connect(function()
	if open then
		return
	end
	if found < needed then
		playSound("Click", part)
		show("Locked. " .. (needed - found) .. (if needed - found == 1 then " key" else " keys") .. " to go")
		return
	end
	open = true
	lock.Enabled = false
	playSound("Win", part)
	show("The gate is open. Get out!")
	swing(true)
end)

local out = {}
manor.Gate:WaitForChild("Exit").Touched:Connect(function(hit)
	local player = playerFromHit(hit)
	if not player or not open or out[player] then
		return
	end
	out[player] = true
	leaderstat(player, "Escapes", 0).Value += 1
	playSound("Win", part)
	show(player.DisplayName .. " got out alive")
	restart = true
end)

-- ── Lamps ────────────────────────────────────────────────────────────────────

local lamps = {}
for _, light in manor:GetDescendants() do
	if light:IsA("PointLight") and light:GetAttribute("Flicker") then
		table.insert(lamps, { light = light, full = light.Brightness, part = light.Parent })
	end
end
task.spawn(function()
	while true do
		task.wait(0.12)
		for _, lamp in lamps do
			local near = monsterRoot and (monsterRoot.Position - lamp.part.Position).Magnitude < 34
			local dark = math.random() < if near then 0.45 else 0.03
			lamp.light.Brightness = lamp.full * if dark then 0.12 else 1
		end
	end
end)

-- ── The Watcher ──────────────────────────────────────────────────────────────

local nodes = {}
for _, p in manor:WaitForChild("Nodes"):GetChildren() do
	table.insert(nodes, { at = p.Position, to = {}, name = p.Name })
end
local sight = RaycastParams.new()
sight.FilterType = Enum.RaycastFilterType.Exclude

local function clear(a, b)
	local ignore = { keys, manor.Nodes, manor.Gate }
	if monster then
		table.insert(ignore, monster)
	end
	for _, player in Players:GetPlayers() do
		if player.Character then
			table.insert(ignore, player.Character)
		end
	end
	sight.FilterDescendantsInstances = ignore
	return workspace:Raycast(a, b - a, sight) == nil
end

-- Two places are joined when you can walk straight from one to the other.
for i, a in nodes do
	for j = i + 1, #nodes do
		local b = nodes[j]
		if (a.at - b.at).Magnitude < 62 and clear(a.at, b.at) then
			table.insert(a.to, b)
			table.insert(b.to, a)
		end
	end
end

local function closest(position)
	local best, distance = nodes[1], math.huge
	for _, node in nodes do
		local d = (node.at - position).Magnitude
		if d < distance and (d < 6 or clear(position, node.at)) then
			best, distance = node, d
		end
	end
	return best
end

-- The shortest way through the house, as a list of places.
local function route(from, to)
	local cost, before, todo = { [from] = 0 }, {}, { from }
	while #todo > 0 do
		local pick = 1
		for i, node in todo do
			if cost[node] < cost[todo[pick]] then
				pick = i
			end
		end
		local node = table.remove(todo, pick)
		if node == to then
			break
		end
		for _, other in node.to do
			local c = cost[node] + (node.at - other.at).Magnitude
			if not cost[other] or c < cost[other] then
				cost[other] = c
				before[other] = node
				table.insert(todo, other)
			end
		end
	end
	local way, at = {}, to
	while at do
		table.insert(way, 1, at)
		at = before[at]
	end
	return way
end

local function flat(v)
	return Vector3.new(v.X, 0, v.Z)
end

local function visible(root)
	local best, distance = nil, setting("Sight", 48)
	for _, player in Players:GetPlayers() do
		local character = player.Character
		local humanoid = character and character:FindFirstChildOfClass("Humanoid")
		local body = character and character:FindFirstChild("HumanoidRootPart")
		if humanoid and body and humanoid.Health > 0 and not player:GetAttribute("Hidden") then
			local d = (body.Position - root.Position).Magnitude
			if d < distance and clear(root.Position + Vector3.new(0, 1, 0), body.Position) then
				best, distance = player, d
			end
		end
	end
	return best, distance
end

local function wake()
	local start = manor.Nodes:FindFirstChild("Start") or manor.Nodes:GetChildren()[1]
	local model, humanoid, root = makeEnemy("Watcher", start.Position - Vector3.new(0, 3, 0), 1, 1e6, setting("WalkSpeed", 8))
	model.Name = "Watcher"
	CollectionService:RemoveTag(model, "RushEnemy") -- no weapon works on it
	model:SetAttribute("BodyHeight", model.Body.Size.Y)
	local glow = Instance.new("PointLight")
	glow.Color = Color3.fromRGB(255, 60, 40)
	glow.Range = 12
	glow.Brightness = 1.4
	glow.Parent = model.Head
	model.Parent = workspace
	pcall(function()
		root:SetNetworkOwner(nil)
	end)
	monster, monsterRoot = model, root

	local way, step, prey, lastSeen, rest, stuck, last = {}, 0, nil, 0, 0, 0, root.Position
	while model.Parent do
		task.wait(0.1)
		step += 1
		animate(model, root, 1, step)
		if root.Position.Y < start.Position.Y - 40 then
			root.CFrame = CFrame.new(start.Position)
		end
		if os.clock() < rest then
			continue
		end
		local seen, distance = visible(root)
		if seen then
			if prey ~= seen and os.clock() - lastSeen > 4 then
				playSound("Draw", root)
			end
			prey, lastSeen, way = seen, os.clock(), {}
		elseif prey and os.clock() - lastSeen > setting("Forgets", 5) then
			prey, way = nil, {}
		end
		workspace:SetAttribute("Hunting", if prey then prey.UserId else 0)
		if seen then
			local body = seen.Character.HumanoidRootPart
			humanoid.WalkSpeed = setting("RunSpeed", 14.5)
			humanoid:MoveTo(body.Position)
			if distance < 4.5 then
				seen.Character:FindFirstChildOfClass("Humanoid"):TakeDamage(setting("Damage", 60))
				playSound("Hurt", body)
				rest = os.clock() + 2.5
				humanoid:MoveTo(root.Position)
			end
			continue
		end
		if #way == 0 then
			-- Go where the player was last seen, or anywhere at all.
			local goal = nodes[math.random(#nodes)]
			local body = prey and prey.Character and prey.Character:FindFirstChild("HumanoidRootPart")
			if body and not prey:GetAttribute("Hidden") then
				goal = closest(body.Position)
			end
			way = route(closest(root.Position), goal)
		end
		humanoid.WalkSpeed = if prey then setting("RunSpeed", 14.5) else setting("WalkSpeed", 8)
		local target = way[1]
		if target then
			humanoid:MoveTo(target.at)
			if flat(target.at - root.Position).Magnitude < 2.5 then
				table.remove(way, 1)
			end
		end
		-- Caught on a chair: take another way.
		if step % 10 == 0 then
			stuck = if flat(root.Position - last).Magnitude < 1.5 then stuck + 1 else 0
			last = root.Position
			if stuck >= 2 then
				humanoid.Jump = true
				way = {}
			end
			if stuck >= 5 then
				root.CFrame = CFrame.new(closest(root.Position).at)
				stuck = 0
			end
		end
	end
end

-- ── The night ────────────────────────────────────────────────────────────────

while true do
	found, open, restart = 0, false, false
	out = {}
	lock.Enabled = true
	swing(false)
	hideKeys()
	show("The gate fell shut. Find " .. needed .. " keys")
	local watcher = task.spawn(wake)
	repeat
		task.wait(0.5)
	until restart
	for _ = 1, setting("Goodbye", 20) do
		task.wait(1)
		local left = false
		for _, player in Players:GetPlayers() do
			left = left or not out[player]
		end
		if not left then
			break
		end
	end
	task.wait(3)
	task.cancel(watcher)
	if monster then
		monster:Destroy()
	end
	monster, monsterRoot = nil, nil
	workspace:SetAttribute("Hunting", 0)
	for _, player in Players:GetPlayers() do
		leaderstat(player, "Keys", 0).Value = 0
		task.spawn(function()
			player:LoadCharacter()
		end)
	end
	task.wait(1)
end
