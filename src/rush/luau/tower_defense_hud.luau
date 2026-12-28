-- Tower Defense screen: shows the wave, and what you can build where you stand.
local player = game:GetService("Players").LocalPlayer
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local remotes = ReplicatedStorage:WaitForChild("DefenseRemotes")
local designs = ReplicatedStorage:WaitForChild("Towers")
local pads = workspace:WaitForChild("Defense"):WaitForChild("Pads")
local gui = script.Parent
local top, message, start = gui:WaitForChild("Top"), gui:WaitForChild("Message"), gui:WaitForChild("Start")
local buildBar, towerBar = gui:WaitForChild("Build"), gui:WaitForChild("Tower")
local pad = nil

local function coins()
	local stats = player:FindFirstChild("leaderstats")
	local value = stats and stats:FindFirstChild("Coins")
	return if value then value.Value else 0
end

-- A pale ring on the ground: how far a tower reaches.
local ring = Instance.new("Part")
ring.Name = "Reach"
ring.Shape = Enum.PartType.Cylinder
ring.Material = Enum.Material.Neon
ring.Color = Color3.fromRGB(120, 200, 255)
ring.Transparency = 0.82
ring.Anchored = true
ring.CanCollide = false
ring.CanTouch = false
ring.CanQuery = false
ring.CastShadow = false

local function show()
	local waves, wave = workspace:GetAttribute("Waves") or 10, workspace:GetAttribute("Wave") or 0
	top.Wave.Text = "Wave " .. wave .. " of " .. waves
	top.Base.Text = "Castle " .. (workspace:GetAttribute("Base") or 0)
	top.Coins.Text = coins() .. " coins"
	local nextIn = workspace:GetAttribute("NextIn") or 0
	start.Visible = not workspace:GetAttribute("Running") and nextIn > 0
	start.Text = "Start wave " .. (wave + 1) .. "\n" .. nextIn .. " s"
	local kind = if pad then pad:GetAttribute("Tower") or "" else ""
	buildBar.Visible = pad ~= nil and kind == ""
	towerBar.Visible = pad ~= nil and kind ~= ""
	local reach = 0
	if buildBar.Visible then
		for _, design in designs:GetChildren() do
			local button = buildBar:FindFirstChild(design.Name)
			if button then
				local price = design:GetAttribute("Price")
				button.Text = design.Name .. "\n" .. price
				button.BackgroundTransparency = if coins() >= price then 0 else 0.45
			end
		end
	elseif towerBar.Visible then
		reach = pad:GetAttribute("Range") or 0
		local price = pad:GetAttribute("Upgrade") or 0
		towerBar.Upgrade.Text = if price > 0 then "Upgrade\n" .. price else "Best level"
		towerBar.Upgrade.BackgroundTransparency = if price > 0 and coins() >= price then 0 else 0.45
		towerBar.Sell.Text = "Sell\n+" .. (pad:GetAttribute("Sell") or 0)
	end
	if reach > 0 then
		ring.Size = Vector3.new(0.15, reach * 2, reach * 2)
		ring.CFrame = CFrame.new(pad.Position + Vector3.new(0, 0.3, 0)) * CFrame.Angles(0, 0, math.pi / 2)
		ring.Parent = workspace
	else
		ring.Parent = nil
	end
end

for _, name in { "Arrow", "Cannon", "Frost" } do
	buildBar:WaitForChild(name).Activated:Connect(function()
		if pad then
			remotes.Do:FireServer("Build", pad, name)
		end
	end)
end
for _, name in { "Upgrade", "Sell" } do
	towerBar:WaitForChild(name).Activated:Connect(function()
		if pad then
			remotes.Do:FireServer(name, pad)
		end
	end)
end
start.Activated:Connect(function()
	remotes.Do:FireServer("Start")
end)

local turn = 0
local function say(words)
	turn += 1
	local mine = turn
	message.Text = words
	message.Visible = words ~= ""
	task.wait(4)
	if mine == turn then
		message.Visible = false
	end
end
workspace:GetAttributeChangedSignal("Message"):Connect(function()
	say(workspace:GetAttribute("Message") or "")
end)
remotes.Say.OnClientEvent:Connect(say)
task.spawn(say, workspace:GetAttribute("Message") or "")

while true do
	local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
	local best, distance = nil, 11
	if root then
		for _, p in pads:GetChildren() do
			local away = p.Position - root.Position
			local d = Vector3.new(away.X, 0, away.Z).Magnitude
			if d < distance then
				best, distance = p, d
			end
		end
	end
	pad = best
	show()
	task.wait(0.15)
end
