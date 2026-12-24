local CollectionService = game:GetService("CollectionService")

-- What a weapon is made of: { name, size, offset from the hand, color, neon }.
local WOOD, STEEL, GOLD = Color3.fromRGB(110, 74, 46), Color3.fromRGB(214, 226, 240), Color3.fromRGB(250, 204, 21)
local DARK, BLUE = Color3.fromRGB(46, 52, 66), Color3.fromRGB(80, 190, 255)
local WEAPONS = {
	Sword = {
		{ "Guard", Vector3.new(1.5, 0.3, 0.5), Vector3.new(0, 0.8, 0), GOLD },
		{ "Blade", Vector3.new(0.5, 4, 0.16), Vector3.new(0, 2.9, 0), STEEL },
	},
	Hammer = {
		{ "Pole", Vector3.new(0.35, 3.4, 0.35), Vector3.new(0, 1.6, 0), WOOD },
		{ "Top", Vector3.new(1.5, 1.4, 2.6), Vector3.new(0, 3.6, 0), Color3.fromRGB(120, 128, 146) },
		{ "Band", Vector3.new(1.6, 0.4, 0.6), Vector3.new(0, 3.6, 0), GOLD },
	},
	Blaster = {
		{ "Grip", Vector3.new(0.42, 0.55, 1), Vector3.new(0, -0.1, -0.1), WOOD },
		{ "Barrel", Vector3.new(0.6, 2.4, 0.7), Vector3.new(0, 0.9, 0.5), DARK },
		{ "Tip", Vector3.new(0.4, 0.4, 0.5), Vector3.new(0, 2.2, 0.5), BLUE, true },
		{ "Cell", Vector3.new(0.7, 0.7, 0.3), Vector3.new(0, 0.6, 0.95), BLUE, true },
	},
}

-- Everyone this player may hit: enemies, and other players when that is on.
local function targetsFor(player)
	local list = {}
	local models = CollectionService:GetTagged("RushEnemy")
	if setting("HitPlayers", false) then
		for _, other in Players:GetPlayers() do
			if other ~= player and other.Character then
				table.insert(models, other.Character)
			end
		end
	end
	for _, model in models do
		local humanoid = model:FindFirstChildOfClass("Humanoid")
		local root = model:FindFirstChild("HumanoidRootPart")
		if humanoid and root and humanoid.Health > 0 then
			table.insert(list, { humanoid = humanoid, root = root, size = root.Size.X / 2 })
		end
	end
	return list
end

local function strike(player, target, damage, push)
	target.humanoid:SetAttribute("LastHitBy", player.UserId)
	target.humanoid:TakeDamage(damage)
	if push then
		pcall(function()
			target.root.AssemblyLinearVelocity += push
		end)
	end
end

-- A streak of light that fades: a blaster shot or a hammer's shock ring.
local function flash(size, cframe, color, shape)
	local p = Instance.new("Part")
	p.Name = "Flash"
	p.Shape = shape or Enum.PartType.Block
	p.Size = size
	p.CFrame = cframe
	p.Color = color
	p.Material = Enum.Material.Neon
	p.Transparency = 0.25
	p.Anchored = true
	p.CanCollide = false
	p.CanTouch = false
	p.CanQuery = false
	p.Parent = workspace
	game:GetService("Debris"):AddItem(p, 0.12)
end

local function useWeapon(kind, player, root, damage, range)
	local look = root.CFrame.LookVector
	if kind == "Blaster" then
		-- Aims by itself at the closest enemy in front, so it works with one thumb.
		playSound("Shoot", root)
		local aim, best = nil, range
		for _, target in targetsFor(player) do
			local offset = target.root.Position - root.Position
			if offset.Magnitude < best and look:Dot(offset.Unit) > 0.5 then
				aim, best = target, offset.Magnitude
			end
		end
		local from = root.Position + look * 1.5
		local goal = if aim then aim.root.Position else from + look * range
		local params = RaycastParams.new()
		params.FilterDescendantsInstances = { player.Character }
		params.FilterType = Enum.RaycastFilterType.Exclude
		local wall = workspace:Raycast(from, goal - from, params)
		if wall and not (aim and wall.Instance:IsDescendantOf(aim.root.Parent)) then
			goal, aim = wall.Position, nil
		end
		flash(Vector3.new(0.25, 0.25, (goal - from).Magnitude), CFrame.lookAt((from + goal) / 2, goal), BLUE)
		if aim then
			strike(player, aim, damage, look * 12)
		end
	elseif kind == "Hammer" then
		playSound("Smash", root)
		flash(Vector3.new(0.3, range * 2, range * 2), CFrame.new(root.Position - Vector3.new(0, 2.6, 0)) * CFrame.Angles(0, 0, math.pi / 2), GOLD, Enum.PartType.Cylinder)
		for _, target in targetsFor(player) do
			local offset = target.root.Position - root.Position
			if offset.Magnitude < range + target.size then
				strike(player, target, damage, Vector3.new(offset.X, 0, offset.Z) * 2 + Vector3.new(0, 25, 0))
			end
		end
	else
		playSound("Swing", root)
		for _, target in targetsFor(player) do
			local offset = target.root.Position - root.Position
			local near = offset.Magnitude < 3
			if offset.Magnitude < range + target.size and (near or look:Dot(offset.Unit) > 0.2) then
				strike(player, target, damage, look * 22)
			end
		end
	end
end

-- Seconds between two hits.
local WAIT = { Sword = 0.45, Hammer = 1.1, Blaster = 0.35 }

local function giveWeapon(player, kind, damage, range)
	local character = player.Character
	local bag = player:FindFirstChildOfClass("Backpack")
	if not character or not bag or character:FindFirstChild(kind) or bag:FindFirstChild(kind) then
		return false
	end
	local tool = Instance.new("Tool")
	tool.Name = kind
	tool.ToolTip = "Tap to use"
	tool.CanBeDropped = false
	local handle = Instance.new("Part")
	handle.Name = "Handle"
	handle.Size = Vector3.new(0.4, 1.3, 0.4)
	handle.Color = WOOD
	handle.CanCollide = false
	handle.Massless = true
	handle.Parent = tool
	for _, look in WEAPONS[kind] do
		local p = Instance.new("Part")
		p.Name = look[1]
		p.Size = look[2]
		p.Color = look[4]
		p.Material = if look[5] then Enum.Material.Neon else Enum.Material.SmoothPlastic
		p.CanCollide = false
		p.Massless = true
		p.CFrame = handle.CFrame * CFrame.new(look[3])
		local weld = Instance.new("Weld")
		weld.Part0 = handle
		weld.Part1 = p
		weld.C0 = CFrame.new(look[3])
		weld.Parent = p
		p.Parent = tool
	end
	tool.Grip = if kind == "Blaster" then CFrame.new(0, -0.2, 0) * CFrame.Angles(math.rad(90), 0, 0) else CFrame.new(0, -0.3, 0)

	local ready = true
	tool.Activated:Connect(function()
		local body = tool.Parent
		local root = body and body:FindFirstChild("HumanoidRootPart")
		local humanoid = body and body:FindFirstChildOfClass("Humanoid")
		if not ready or not root or not humanoid or humanoid.Health <= 0 then
			return
		end
		ready = false
		if kind ~= "Blaster" then
			-- Roblox's own swing animation looks for this value.
			local swing = Instance.new("StringValue")
			swing.Name = "toolanim"
			swing.Value = "Slash"
			swing.Parent = tool
			game:GetService("Debris"):AddItem(swing, 0.5)
		end
		useWeapon(kind, player, root, damage, range)
		task.wait(WAIT[kind])
		ready = true
	end)
	tool.Parent = bag
	local humanoid = character:FindFirstChildOfClass("Humanoid")
	if humanoid then
		humanoid:EquipTool(tool)
	end
	playSound("Draw", character:FindFirstChild("HumanoidRootPart"))
	return true
end

-- Gives the weapon again after the player comes back.
local function keepWeapon(player, kind, damage, range)
	player:SetAttribute("RushItem" .. kind, damage) -- "Save progress" looks for this
	if player:GetAttribute("RushKeep" .. kind) then
		return
	end
	player:SetAttribute("RushKeep" .. kind, true)
	player.CharacterAdded:Connect(function(character)
		character:WaitForChild("Humanoid", 5)
		player:WaitForChild("Backpack", 5)
		task.wait(0.2)
		giveWeapon(player, kind, damage, range)
	end)
end

local RANGE = { Sword = 9, Hammer = 11, Blaster = 70 }
