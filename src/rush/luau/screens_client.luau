-- Rush Screens (made by RushStudio's screen maker)
-- The player's half: fits every screen size, fills in bars and counters, and
-- does what the buttons say. A screen is a ScreenGui with the attribute
-- RushScreen; its things are inside "Root".
local Players = game:GetService("Players")
local ReplicatedStorage = game:GetService("ReplicatedStorage")
local StarterGui = game:GetService("StarterGui")
local TweenService = game:GetService("TweenService")

local player = Players.LocalPlayer
local gui = player:WaitForChild("PlayerGui")
local remote = ReplicatedStorage:WaitForChild("RushScreens")
local screens = {} -- name -> ScreenGui
local covers = {} -- screens that lie over the game until they're closed

local click = Instance.new("Sound")
click.SoundId = "rbxasset://sounds/switch.mp3"
click.Volume = 0.6
click.Parent = gui

-- A short message at the top.
local noteGui, note
local function say(words)
	if not noteGui then
		noteGui = Instance.new("ScreenGui")
		noteGui.Name = "RushNote"
		noteGui.ResetOnSpawn = false
		noteGui.DisplayOrder = 50
		noteGui.Parent = gui
	end
	if note then
		note:Destroy()
	end
	local label = Instance.new("TextLabel")
	label.AnchorPoint = Vector2.new(0.5, 0)
	label.Position = UDim2.new(0.5, 0, 0, 10)
	label.AutomaticSize = Enum.AutomaticSize.XY
	label.Size = UDim2.fromOffset(0, 36)
	label.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
	label.BackgroundTransparency = 0.1
	label.TextColor3 = Color3.new(1, 1, 1)
	label.Font = Enum.Font.GothamMedium
	label.TextSize = 15
	label.TextWrapped = true
	label.Text = words
	local pad = Instance.new("UIPadding")
	pad.PaddingLeft, pad.PaddingRight = UDim.new(0, 16), UDim.new(0, 16)
	pad.PaddingTop, pad.PaddingBottom = UDim.new(0, 8), UDim.new(0, 8)
	pad.Parent = label
	local round = Instance.new("UICorner")
	round.CornerRadius = UDim.new(0, 14)
	round.Parent = label
	local most = Instance.new("UISizeConstraint")
	most.MaxSize = Vector2.new(420, 120)
	most.Parent = label
	label.Parent = noteGui
	note = label
	task.delay(3, function()
		if note == label then
			label:Destroy()
			note = nil
		end
	end)
end

-- While a screen that players wait for is open, they stand still. While one
-- lies over the game, Roblox's chat and item bar stay out of its way.
local wereOn
local function waitOrGo()
	local wait_, covered = false, false
	for _, screen in screens do
		if screen.Enabled then
			wait_ = wait_ or screen:GetAttribute("Hold") == true
			covered = covered or covers[screen] == true
		end
	end
	if covered and not wereOn then
		wereOn = {}
		for _, kind in { Enum.CoreGuiType.Chat, Enum.CoreGuiType.Backpack } do
			wereOn[kind] = StarterGui:GetCoreGuiEnabled(kind)
			StarterGui:SetCoreGuiEnabled(kind, false)
		end
	elseif not covered and wereOn then
		for kind, on in wereOn do
			StarterGui:SetCoreGuiEnabled(kind, on)
		end
		wereOn = nil
	end
	local body = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
	if body and (wait_ or body:GetAttribute("RushWaiting")) then
		body.Anchored = wait_
		body:SetAttribute("RushWaiting", wait_ or nil)
	end
end
player.CharacterAdded:Connect(function(character)
	character:WaitForChild("HumanoidRootPart", 10)
	task.wait()
	waitOrGo()
end)

local function show(screen, open)
	if not screen or screen.Enabled == open then
		return
	end
	screen.Enabled = open
	local root = screen:FindFirstChild("Root")
	if open and root then
		root.Position = UDim2.new(0.5, 0, 0.5, 18)
		TweenService:Create(root, TweenInfo.new(0.28, Enum.EasingStyle.Quint, Enum.EasingDirection.Out), { Position = UDim2.fromScale(0.5, 0.5) }):Play()
	end
	waitOrGo()
end

-- Everything was drawn for a phone. Other screens get it bigger or smaller,
-- and each thing keeps to its own corner or edge.
local function fit(screen, root, scale)
	local size = screen.AbsoluteSize
	if size.X < 2 or size.Y < 2 then
		return
	end
	local s = math.clamp(if size.X >= size.Y then math.min(size.X / 800, size.Y / 360) else size.X / 520, 0.6, 1.5)
	scale.Scale = s
	root.Size = UDim2.fromScale(1 / s, 1 / s)
end

local function health(item)
	local fill, words = item:FindFirstChild("Fill"), item:FindFirstChild("Words")
	local function follow(character)
		local humanoid = character:WaitForChild("Humanoid", 10)
		if not humanoid then
			return
		end
		local function update()
			local share = if humanoid.MaxHealth > 0 then math.clamp(humanoid.Health / humanoid.MaxHealth, 0, 1) else 0
			if fill then
				TweenService:Create(fill, TweenInfo.new(0.2), { Size = UDim2.fromScale(share, 1) }):Play()
			end
			if words then
				words.Text = tostring(math.ceil(humanoid.Health))
			end
		end
		humanoid.HealthChanged:Connect(update)
		humanoid:GetPropertyChangedSignal("MaxHealth"):Connect(update)
		update()
	end
	player.CharacterAdded:Connect(follow)
	if player.Character then
		follow(player.Character)
	end
end

-- 1250 -> 1,250
local function pretty(value)
	if type(value) ~= "number" then
		return tostring(value)
	end
	local text = tostring(math.floor(value))
	repeat
		local again
		text, again = string.gsub(text, "^(-?%d+)(%d%d%d)", "%1,%2")
	until again == 0
	return text
end

local function counter(item)
	local words = item:FindFirstChild("Words")
	local stats = player:WaitForChild("leaderstats", 60)
	local value = stats and stats:WaitForChild(item:GetAttribute("Stat") or "Coins", 60)
	if words and value then
		words.Text = pretty(value.Value)
		value.Changed:Connect(function(now)
			words.Text = pretty(now)
		end)
	end
end

local function press(screen, item)
	click:Play()
	local action, target = item:GetAttribute("Action") or "Nothing", item:GetAttribute("Target") or ""
	if action == "Open a screen" then
		if screens[target] then
			show(screens[target], true)
		else
			say('There is no screen called "' .. target .. '".')
		end
	elseif action == "Close this screen" then
		show(screen, false)
	elseif action == "Start the game" then
		for _, other in screens do
			if other == screen or other:GetAttribute("Hold") then
				show(other, false)
			end
		end
	elseif action == "Say something" then
		say(target)
	elseif action == "Buy" or action == "Sell for Robux" or action == "Go to a place" then
		remote:FireServer(screen.Name, item.Name)
	end
end

local function add(screen)
	if not screen:IsA("ScreenGui") or not screen:GetAttribute("RushScreen") then
		return
	end
	local root = screen:WaitForChild("Root", 10)
	local scale = root and root:FindFirstChildOfClass("UIScale")
	if not scale then
		return
	end
	screens[screen.Name] = screen
	fit(screen, root, scale)
	screen:GetPropertyChangedSignal("AbsoluteSize"):Connect(function()
		fit(screen, root, scale)
	end)
	for _, item in root:GetChildren() do
		local kind, action = item:GetAttribute("Kind"), item:GetAttribute("Action")
		if action == "Close this screen" or action == "Start the game" then
			covers[screen] = true
		end
		if kind == "Button" then
			item.Activated:Connect(function()
				press(screen, item)
			end)
		elseif kind == "Health" then
			task.spawn(health, item)
		elseif kind == "Counter" then
			task.spawn(counter, item)
		end
	end
	waitOrGo()
end
gui.ChildAdded:Connect(add)
for _, screen in gui:GetChildren() do
	task.spawn(add, screen)
end

remote.OnClientEvent:Connect(function(what, text)
	if what == "say" then
		say(text)
	elseif what == "open" then
		if screens[text] then
			show(screens[text], true)
		else
			say('There is no screen called "' .. text .. '".')
		end
	end
end)
