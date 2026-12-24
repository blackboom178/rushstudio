local RunService = game:GetService("RunService")

-- What each pet is made of: { name, size, offset, color, neon }. -Z is forward.
local WHITE, INK = Color3.fromRGB(245, 247, 250), Color3.fromRGB(24, 26, 34)
local TAN, CREAM = Color3.fromRGB(196, 140, 84), Color3.fromRGB(240, 214, 176)
local GREY, PINK = Color3.fromRGB(120, 128, 146), Color3.fromRGB(255, 150, 170)
local RED, GOLD = Color3.fromRGB(226, 74, 74), Color3.fromRGB(250, 204, 21)
local BROWN, STEEL = Color3.fromRGB(110, 74, 46), Color3.fromRGB(150, 160, 176)
local LOOKS = {
	Dog = {
		{ "Body", Vector3.new(1.3, 1.1, 1.9), Vector3.new(0, 0, 0), TAN },
		{ "Head", Vector3.new(1.4, 1.3, 1.2), Vector3.new(0, 0.9, -1.1), TAN },
		{ "Snout", Vector3.new(0.8, 0.55, 0.5), Vector3.new(0, 0.65, -1.85), CREAM },
		{ "Nose", Vector3.new(0.35, 0.25, 0.15), Vector3.new(0, 0.85, -2.1), INK },
		{ "EarL", Vector3.new(0.3, 0.9, 0.6), Vector3.new(-0.8, 0.95, -1), BROWN },
		{ "EarR", Vector3.new(0.3, 0.9, 0.6), Vector3.new(0.8, 0.95, -1), BROWN },
		{ "EyeL", Vector3.new(0.22, 0.3, 0.1), Vector3.new(-0.36, 1.1, -1.72), INK },
		{ "EyeR", Vector3.new(0.22, 0.3, 0.1), Vector3.new(0.36, 1.1, -1.72), INK },
		{ "Legs", Vector3.new(1.1, 0.7, 1.6), Vector3.new(0, -0.8, 0), CREAM },
		{ "Tail", Vector3.new(0.35, 0.9, 0.35), Vector3.new(0, 0.7, 1), TAN },
	},
	Cat = {
		{ "Body", Vector3.new(1.1, 1, 1.8), Vector3.new(0, 0, 0), GREY },
		{ "Head", Vector3.new(1.4, 1.2, 1.1), Vector3.new(0, 0.9, -1.1), GREY },
		{ "Snout", Vector3.new(0.6, 0.4, 0.2), Vector3.new(0, 0.65, -1.7), WHITE },
		{ "Nose", Vector3.new(0.22, 0.16, 0.12), Vector3.new(0, 0.8, -1.8), PINK },
		{ "EarL", Vector3.new(0.42, 0.55, 0.25), Vector3.new(-0.45, 1.7, -1.1), PINK },
		{ "EarR", Vector3.new(0.42, 0.55, 0.25), Vector3.new(0.45, 1.7, -1.1), PINK },
		{ "EyeL", Vector3.new(0.26, 0.36, 0.1), Vector3.new(-0.36, 1.05, -1.68), GOLD },
		{ "EyeR", Vector3.new(0.26, 0.36, 0.1), Vector3.new(0.36, 1.05, -1.68), GOLD },
		{ "Legs", Vector3.new(0.9, 0.7, 1.5), Vector3.new(0, -0.8, 0), WHITE },
		{ "Tail", Vector3.new(0.28, 1.4, 0.28), Vector3.new(0, 0.9, 0.95), GREY },
	},
	Dragon = {
		{ "Body", Vector3.new(1.4, 1.3, 1.9), Vector3.new(0, 0, 0), RED },
		{ "Belly", Vector3.new(1, 0.9, 1.5), Vector3.new(0, -0.3, -0.25), GOLD },
		{ "Head", Vector3.new(1.3, 1.1, 1.3), Vector3.new(0, 1.05, -1.1), RED },
		{ "Snout", Vector3.new(0.9, 0.5, 0.6), Vector3.new(0, 0.8, -1.95), RED },
		{ "HornL", Vector3.new(0.25, 0.7, 0.25), Vector3.new(-0.4, 1.85, -0.85), GOLD },
		{ "HornR", Vector3.new(0.25, 0.7, 0.25), Vector3.new(0.4, 1.85, -0.85), GOLD },
		{ "EyeL", Vector3.new(0.12, 0.3, 0.3), Vector3.new(-0.66, 1.2, -1.4), GOLD, true },
		{ "EyeR", Vector3.new(0.12, 0.3, 0.3), Vector3.new(0.66, 1.2, -1.4), GOLD, true },
		{ "WingL", Vector3.new(1.7, 0.15, 1.2), Vector3.new(-1.45, 0.7, 0.1), Color3.fromRGB(255, 140, 90) },
		{ "WingR", Vector3.new(1.7, 0.15, 1.2), Vector3.new(1.45, 0.7, 0.1), Color3.fromRGB(255, 140, 90) },
		{ "Tail", Vector3.new(0.5, 0.45, 1.2), Vector3.new(0, -0.1, 1.4), RED },
	},
	Robot = {
		{ "Body", Vector3.new(1.4, 1.2, 1.4), Vector3.new(0, 0, 0), STEEL },
		{ "Head", Vector3.new(1.2, 0.9, 1.1), Vector3.new(0, 1.1, -0.1), WHITE },
		{ "Visor", Vector3.new(0.95, 0.35, 0.1), Vector3.new(0, 1.15, -0.7), Color3.fromRGB(80, 200, 255), true },
		{ "Stick", Vector3.new(0.12, 0.6, 0.12), Vector3.new(0, 1.8, -0.1), GREY },
		{ "Bulb", Vector3.new(0.3, 0.3, 0.3), Vector3.new(0, 2.2, -0.1), RED, true },
		{ "Glow", Vector3.new(0.9, 0.2, 0.9), Vector3.new(0, -0.8, 0), Color3.fromRGB(80, 200, 255), true },
	},
}
local FLIES = { Dragon = true, Robot = true }

local KIND = setting("Pet", "Dog")
local NAME = setting("PetName", "")
-- How a player's pet is remembered: its kind and name.
local MINE = KIND .. ":" .. NAME

local function build(player)
	local model = Instance.new("Model")
	model.Name = "Pet"
	local root = Instance.new("Part")
	root.Name = "Root"
	root.Size = Vector3.new(1, 1, 1)
	root.Transparency = 1
	root.CanCollide = false
	root.CanQuery = false
	root.CanTouch = false
	root.Parent = model
	model.PrimaryPart = root
	for _, look in LOOKS[KIND] do
		local p = Instance.new("Part")
		p.Name = look[1]
		p.Size = look[2]
		p.Color = look[4]
		p.Material = if look[5] then Enum.Material.Neon else Enum.Material.SmoothPlastic
		p.CanCollide = false
		p.CanQuery = false
		p.CanTouch = false
		p.Massless = true
		p.CFrame = root.CFrame * CFrame.new(look[3])
		local weld = Instance.new("Weld")
		weld.Part0 = root
		weld.Part1 = p
		weld.C0 = CFrame.new(look[3])
		weld.Parent = p
		p.Parent = model
	end
	if NAME ~= "" then
		local tag = Instance.new("BillboardGui")
		tag.Size = UDim2.fromOffset(140, 22)
		tag.StudsOffset = Vector3.new(0, 2.8, 0)
		tag.MaxDistance = 40
		local label = Instance.new("TextLabel")
		label.Size = UDim2.fromScale(1, 1)
		label.BackgroundTransparency = 1
		label.Font = Enum.Font.GothamMedium
		label.TextSize = 14
		label.TextColor3 = Color3.new(1, 1, 1)
		label.TextStrokeTransparency = 0.5
		label.Text = NAME
		label.Parent = tag
		tag.Parent = root
	end

	-- Two soft pulls: to a spot beside the player, and to face the way it goes.
	local hook = Instance.new("Attachment")
	hook.Parent = root
	local pull = Instance.new("AlignPosition")
	pull.Mode = Enum.PositionAlignmentMode.OneAttachment
	pull.Attachment0 = hook
	pull.MaxForce = 40000
	pull.Responsiveness = 14
	pull.MaxVelocity = 60
	pull.Parent = root
	local turn = Instance.new("AlignOrientation")
	turn.Mode = Enum.OrientationAlignmentMode.OneAttachment
	turn.Attachment0 = hook
	turn.MaxTorque = 40000
	turn.Responsiveness = 16
	turn.Parent = root
	return model, root, pull, turn
end

local out = {} -- player -> pet

local function follow(player)
	if out[player] then
		return
	end
	out[player] = true
	local model, root, pull, turn = build(player)
	local fly = FLIES[KIND]
	local rest, clock, facing = Vector3.zero, 0, CFrame.new()
	while player.Parent and player:GetAttribute("RushPet") == MINE do
		local character = player.Character
		local body = character and character:FindFirstChild("HumanoidRootPart")
		if body then
			local side = body.CFrame * CFrame.new(3.2, 0, 3)
			local speed = Vector3.new(body.AssemblyLinearVelocity.X, 0, body.AssemblyLinearVelocity.Z).Magnitude
			clock += 0.1
			local bob = if fly then 1.2 + math.sin(clock * 3) * 0.35 elseif speed > 1 then math.abs(math.sin(clock * 9)) * 0.9 else 0
			rest = Vector3.new(side.X, body.Position.Y - 1.9 + bob, side.Z)
			if not model.Parent or (root.Position - body.Position).Magnitude > 60 then
				model:PivotTo(CFrame.new(rest))
				model.Parent = workspace
				pcall(function()
					root:SetNetworkOwner(player)
				end)
			end
			-- Looks where it goes, and at the player when it stands.
			local way = Vector3.new(rest.X - root.Position.X, 0, rest.Z - root.Position.Z)
			if way.Magnitude < 1.5 then
				way = Vector3.new(body.Position.X - root.Position.X, 0, body.Position.Z - root.Position.Z)
			end
			if way.Magnitude > 0.2 then
				facing = CFrame.lookAt(Vector3.zero, way)
			end
			pull.Position = rest
			turn.CFrame = facing
		end
		task.wait(0.1)
	end
	model:Destroy()
	out[player] = nil
end

local function watch(player)
	local function changed()
		if player:GetAttribute("RushPet") == MINE then
			task.spawn(follow, player)
		end
	end
	player:GetAttributeChangedSignal("RushPet"):Connect(changed)
	changed()
end
Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	watch(player)
end

local prompt = Instance.new("ProximityPrompt")
prompt.ObjectText = if NAME ~= "" then NAME else KIND
prompt.HoldDuration = 0.2
prompt.MaxActivationDistance = 10
prompt.RequiresLineOfSight = false
prompt.Parent = part

local price = math.floor(setting("Price", 50))
local stat = setting("Stat", "Coins")
local function offer()
	prompt.ActionText = if price > 0 then "Adopt for " .. price .. " " .. stat else "Adopt"
end
offer()

local busy = false
prompt.Triggered:Connect(function(player)
	if busy then
		return
	end
	busy = true
	if player:GetAttribute("RushPet") == MINE then
		player:SetAttribute("RushPet", nil)
		prompt.ActionText = "It stays here now"
		playSound("Click")
	else
		local wallet = leaderstat(player, stat, 0)
		-- Once it's yours, it comes along again for free.
		local owned = player:GetAttribute("RushPetOwned" .. KIND)
		if owned or wallet.Value >= price then
			if not owned then
				wallet.Value -= price
				player:SetAttribute("RushPetOwned" .. KIND, true)
			end
			player:SetAttribute("RushPet", MINE)
			prompt.ActionText = "It follows you!"
			playSound("Buy")
		else
			prompt.ActionText = "You need " .. (price - wallet.Value) .. " more"
			playSound("Click")
		end
	end
	task.wait(1.2)
	offer()
	busy = false
end)
