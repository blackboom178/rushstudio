local CollectionService = game:GetService("CollectionService")
local TweenService = game:GetService("TweenService")

-- What each enemy is made of: { name, size, offset, color, neon }.
-- Change the numbers to make your own.
local GREEN, SKIN = Color3.fromRGB(94, 214, 120), Color3.fromRGB(122, 168, 96)
local WHITE, INK = Color3.fromRGB(245, 247, 250), Color3.fromRGB(24, 26, 34)
local STEEL, RED = Color3.fromRGB(150, 160, 176), Color3.fromRGB(255, 72, 72)
local LOOKS = {
	Slime = {
		{ "Body", Vector3.new(3.6, 2.8, 3.6), Vector3.new(0, -0.1, 0), GREEN },
		{ "Head", Vector3.new(2.6, 0.7, 2.6), Vector3.new(0, 1.6, 0), GREEN },
		{ "EyeL", Vector3.new(0.7, 0.8, 0.2), Vector3.new(-0.75, 0.45, -1.85), WHITE },
		{ "EyeR", Vector3.new(0.7, 0.8, 0.2), Vector3.new(0.75, 0.45, -1.85), WHITE },
		{ "PupilL", Vector3.new(0.35, 0.45, 0.2), Vector3.new(-0.7, 0.4, -1.92), INK },
		{ "PupilR", Vector3.new(0.35, 0.45, 0.2), Vector3.new(0.7, 0.4, -1.92), INK },
	},
	Zombie = {
		{ "Body", Vector3.new(2, 2, 1), Vector3.new(0, 0.5, 0), Color3.fromRGB(70, 92, 140) },
		{ "Head", Vector3.new(1.2, 1.2, 1.2), Vector3.new(0, 2.1, 0), SKIN },
		{ "EyeL", Vector3.new(0.25, 0.25, 0.1), Vector3.new(-0.28, 2.2, -0.61), RED, true },
		{ "EyeR", Vector3.new(0.25, 0.25, 0.1), Vector3.new(0.28, 2.2, -0.61), RED, true },
		{ "ArmL", Vector3.new(0.9, 0.9, 2), Vector3.new(-1.45, 1, -0.9), SKIN },
		{ "ArmR", Vector3.new(0.9, 0.9, 2), Vector3.new(1.45, 1, -0.9), SKIN },
		{ "LegL", Vector3.new(0.95, 2, 0.95), Vector3.new(-0.5, -1.5, 0), Color3.fromRGB(58, 50, 46) },
		{ "LegR", Vector3.new(0.95, 2, 0.95), Vector3.new(0.5, -1.5, 0), Color3.fromRGB(58, 50, 46) },
	},
	Robot = {
		{ "Body", Vector3.new(2.6, 2.2, 1.8), Vector3.new(0, 0.3, 0), STEEL },
		{ "Head", Vector3.new(1.7, 1.2, 1.4), Vector3.new(0, 2.1, 0), Color3.fromRGB(196, 204, 218) },
		{ "Visor", Vector3.new(1.3, 0.35, 0.1), Vector3.new(0, 2.2, -0.72), RED, true },
		{ "Core", Vector3.new(0.8, 0.8, 0.1), Vector3.new(0, 0.5, -0.92), Color3.fromRGB(90, 200, 255), true },
		{ "ArmL", Vector3.new(0.7, 2, 0.7), Vector3.new(-1.7, 0.2, -0.1), Color3.fromRGB(92, 100, 116) },
		{ "ArmR", Vector3.new(0.7, 2, 0.7), Vector3.new(1.7, 0.2, -0.1), Color3.fromRGB(92, 100, 116) },
		{ "LegL", Vector3.new(0.9, 1.7, 1.1), Vector3.new(-0.7, -1.65, 0), Color3.fromRGB(92, 100, 116) },
		{ "LegR", Vector3.new(0.9, 1.7, 1.1), Vector3.new(0.7, -1.65, 0), Color3.fromRGB(92, 100, 116) },
	},
	Ghost = {
		{ "Body", Vector3.new(2.4, 2.6, 1.8), Vector3.new(0, 0.3, 0), WHITE },
		{ "Head", Vector3.new(1.9, 1, 1.5), Vector3.new(0, 2, 0), WHITE },
		{ "Tail", Vector3.new(1.5, 0.9, 1.2), Vector3.new(0, -1.4, 0.2), WHITE },
		{ "EyeL", Vector3.new(0.45, 0.7, 0.1), Vector3.new(-0.5, 1.1, -0.92), INK },
		{ "EyeR", Vector3.new(0.45, 0.7, 0.1), Vector3.new(0.5, 1.1, -0.92), INK },
		{ "Mouth", Vector3.new(0.5, 0.4, 0.1), Vector3.new(0, 0.3, -0.92), INK },
	},
}
local CLEAR = { Slime = 0.15, Ghost = 0.35 }

local function healthBar(root, humanoid, height)
	local gui = Instance.new("BillboardGui")
	gui.Name = "HealthBar"
	gui.Size = UDim2.new(4, 0, 0.5, 0)
	gui.StudsOffset = Vector3.new(0, height, 0)
	gui.MaxDistance = 80
	gui.Enabled = false
	local back = Instance.new("Frame")
	back.Size = UDim2.fromScale(1, 1)
	back.BackgroundColor3 = INK
	back.BorderSizePixel = 0
	back.Parent = gui
	local fill = Instance.new("Frame")
	fill.Size = UDim2.fromScale(1, 1)
	fill.BackgroundColor3 = RED
	fill.BorderSizePixel = 0
	fill.Parent = back
	gui.Parent = root
	humanoid.HealthChanged:Connect(function(health)
		gui.Enabled = health > 0 and health < humanoid.MaxHealth
		fill.Size = UDim2.fromScale(math.clamp(health / humanoid.MaxHealth, 0, 1), 1)
	end)
end

-- Enemies walk through each other, so a crowd never piles up on itself.
local PhysicsService = game:GetService("PhysicsService")
pcall(function()
	PhysicsService:RegisterCollisionGroup("RushEnemies")
end)
pcall(function()
	PhysicsService:CollisionGroupSetCollidable("RushEnemies", "RushEnemies", false)
end)

-- Builds one enemy standing at `position`.
local function makeEnemy(kind, position, scale, health, speed)
	local model = Instance.new("Model")
	model.Name = kind
	local root = Instance.new("Part")
	root.Name = "HumanoidRootPart"
	root.Size = Vector3.new(2, 2, 1) * scale
	root.Transparency = 1
	root.CollisionGroup = "RushEnemies"
	root.CFrame = CFrame.new(position + Vector3.new(0, 3.2 * scale, 0))
	root.Parent = model
	model.PrimaryPart = root
	for _, look in LOOKS[kind] or LOOKS.Slime do
		local p = Instance.new("Part")
		p.Name = look[1]
		p.Size = look[2] * scale
		p.Color = look[4]
		p.Material = if look[5] then Enum.Material.Neon else Enum.Material.SmoothPlastic
		p.Transparency = if look[4] == INK then 0 else CLEAR[kind] or 0
		p.CanCollide = false
		p.Massless = true
		p.CFrame = root.CFrame * CFrame.new(look[3] * scale)
		local weld = Instance.new("Weld")
		weld.Part0 = root
		weld.Part1 = p
		weld.C0 = CFrame.new(look[3] * scale)
		weld.Parent = p
		p.Parent = model
	end
	local humanoid = Instance.new("Humanoid")
	humanoid.RigType = Enum.HumanoidRigType.R15
	humanoid.RequiresNeck = false
	humanoid.BreakJointsOnDeath = false
	humanoid.HipHeight = 1.5 * scale
	humanoid.MaxHealth = health
	humanoid.Health = health
	humanoid.WalkSpeed = speed
	humanoid.DisplayDistanceType = Enum.HumanoidDisplayDistanceType.None
	humanoid.Parent = model
	healthBar(root, humanoid, 3.6 * scale)
	CollectionService:AddTag(model, "RushEnemy")
	return model, humanoid, root
end

local function nearestPlayer(position, reach)
	local best, bestRoot, distance = nil, nil, reach
	for _, player in Players:GetPlayers() do
		local character = player.Character
		local humanoid = character and character:FindFirstChildOfClass("Humanoid")
		local root = character and character:FindFirstChild("HumanoidRootPart")
		if humanoid and root and humanoid.Health > 0 then
			local d = (root.Position - position).Magnitude
			if d < distance then
				best, bestRoot, distance = humanoid, root, d
			end
		end
	end
	return best, bestRoot, distance
end

-- Legs swing and slimes hop, a few times a second.
local function animate(model, root, scale, step)
	local legL, legR, body = model:FindFirstChild("LegL"), model:FindFirstChild("LegR"), model:FindFirstChild("Body")
	local moving = Vector3.new(root.AssemblyLinearVelocity.X, 0, root.AssemblyLinearVelocity.Z).Magnitude > 1
	local swing = if moving then math.sin(step * 1.6) else 0
	if legL and legR then
		local up = Vector3.new(0, 0.9, 0) * scale
		for leg, way in { [legL] = 1, [legR] = -1 } do
			local side = if leg == legL then -1 else 1
			local rest = Vector3.new(0.6 * side, -1.6, 0) * scale
			leg.Weld.C0 = CFrame.new(rest + up) * CFrame.Angles(swing * 0.7 * way, 0, 0) * CFrame.new(-up)
		end
	elseif body then
		local squash = 1 + swing * 0.12
		body.Size = Vector3.new(body.Size.X, (model:GetAttribute("BodyHeight") or body.Size.Y) * squash, body.Size.Z)
	end
end

-- Runs one enemy until it is defeated. `home` is where it rests.
local function runEnemy(kind, position, stats, onDefeated)
	local scale = stats.Size
	local model, humanoid, root = makeEnemy(kind, position, scale, stats.Health, stats.Speed)
	local body = model:FindFirstChild("Body")
	model:SetAttribute("BodyHeight", body.Size.Y)
	model.Parent = stats.Folder
	pcall(function()
		root:SetNetworkOwner(nil)
	end)

	local over = false
	local function defeated()
		if over then
			return
		end
		over = true
		CollectionService:RemoveTag(model, "RushEnemy")
		playSound("Pop", root.Parent and root or part)
		local player = Players:GetPlayerByUserId(humanoid:GetAttribute("LastHitBy") or 0)
		if player then
			player:SetAttribute("RushDefeated", (player:GetAttribute("RushDefeated") or 0) + 1) -- quests count these
			local coins = math.floor(stats.Reward * (player:GetAttribute("RushMultiplier") or 1))
			if coins > 0 then
				leaderstat(player, stats.Stat, 0).Value += coins
			end
			if stats.CountStat ~= "" then
				leaderstat(player, stats.CountStat, 0).Value += 1
			end
		end
		root.Anchored = true
		root.CanCollide = false
		for _, p in model:GetDescendants() do
			if p:IsA("BasePart") and p ~= root then
				TweenService:Create(p, TweenInfo.new(0.35), { Transparency = 1, Size = p.Size * 0.2 }):Play()
			end
		end
		task.wait(1.5) -- long enough to hear the pop
		model:Destroy()
		onDefeated(player)
	end
	humanoid.Died:Connect(defeated)

	local lastHealth = humanoid.Health
	humanoid.HealthChanged:Connect(function(health)
		if health > 0 and health < lastHealth then
			playSound("Squish", root)
		end
		lastHealth = health
	end)

	task.spawn(function()
		local step, nextHit, lastSpot = 0, 0, root.Position
		-- Everyone comes from their own side.
		local angle = math.random() * math.pi * 2
		local side = Vector3.new(math.cos(angle), 0, math.sin(angle)) * (1 + 1.5 * scale)
		while not over do
			-- Fell out of the world, or its folder was cleared.
			if not root.Parent or root.Position.Y < position.Y - 60 then
				defeated()
				return
			end
			local target, targetRoot, distance = nearestPlayer(root.Position, stats.Sight)
			if target then
				local reach = 2.2 + 1.6 * scale
				humanoid:MoveTo(targetRoot.Position + side)
				if distance < reach + 1.5 and math.abs(targetRoot.Position.Y - root.Position.Y) < 4 * scale and os.clock() > nextHit then
					nextHit = os.clock() + stats.Cooldown
					target:TakeDamage(stats.Damage)
					playSound("Hurt", targetRoot)
				end
				-- Something is in the way: hop.
				if step % 5 == 4 then
					if distance > reach + 2 and (root.Position - lastSpot).Magnitude < 1 then
						humanoid.Jump = true
					end
					lastSpot = root.Position
				end
			elseif (root.Position - position).Magnitude > 8 * scale then
				humanoid:MoveTo(position)
			end
			step += 1
			animate(model, root, scale, step)
			task.wait(0.15)
		end
	end)
	return model
end

-- A free spot in a ring around the part, on whatever ground is there.
local function spotAround(radius)
	local angle = math.random() * math.pi * 2
	local far = radius * (0.35 + 0.65 * math.sqrt(math.random()))
	local from = part.Position + Vector3.new(math.cos(angle) * far, 12, math.sin(angle) * far)
	local ground = workspace:Raycast(from, Vector3.new(0, -60, 0))
	return if ground then ground.Position else Vector3.new(from.X, part.Position.Y + part.Size.Y / 2, from.Z)
end
