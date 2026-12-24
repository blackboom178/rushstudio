local ReplicatedStorage = game:GetService("ReplicatedStorage")

local NAME = setting("CharacterName", "Mira")
-- This character's quest, by name, so that it can be saved.
local QUEST = "RushQuest" .. string.gsub(NAME, "[^%w]", "")
local LINE = "QuestLine" .. string.gsub(NAME, "[^%w]", "")

local remote = ReplicatedStorage:FindFirstChild("RushTalk")
if not remote then
	remote = Instance.new("RemoteEvent")
	remote.Name = "RushTalk"
	remote.Parent = ReplicatedStorage
end

-- The speech box is a script of its own, kept inside this one.
local function giveScreen(player)
	local gui = player:WaitForChild("PlayerGui", 10)
	if not gui or gui:FindFirstChild("RushTalkScreen") then
		return
	end
	local screen = Instance.new("ScreenGui")
	screen.Name = "RushTalkScreen"
	screen.ResetOnSpawn = false
	screen.DisplayOrder = 5
	local code = script:WaitForChild("Screen"):Clone()
	code.Enabled = true
	code.Parent = screen
	screen.Parent = gui
end

local prompt = Instance.new("ProximityPrompt")
prompt.ActionText = "Talk"
prompt.ObjectText = NAME
prompt.MaxActivationDistance = 12
prompt.RequiresLineOfSight = false
prompt.Parent = part

-- A name over the head.
local tag = Instance.new("BillboardGui")
tag.Name = "NameTag"
tag.Size = UDim2.fromOffset(170, 26)
tag.StudsOffsetWorldSpace = Vector3.new(0, setting("NameHeight", 5), 0)
tag.MaxDistance = 60
local label = Instance.new("TextLabel")
label.Size = UDim2.fromScale(1, 1)
label.BackgroundTransparency = 1
label.Font = Enum.Font.GothamBold
label.TextSize = 17
label.TextColor3 = Color3.new(1, 1, 1)
label.TextStrokeTransparency = 0.4
label.Text = NAME
label.Parent = tag
tag.Parent = part

-- ── The quest ───────────────────────────────────────────────────────────────
local kind = setting("Quest", "None")
local goal = math.max(1, math.floor(setting("Goal", 10)))
local target = setting("Target", "Coins")

-- What to do, in a few words.
local function task_(done)
	if kind == "Collect" then
		return string.format("Collect %s: %d of %d", target, done, goal)
	elseif kind == "Defeat enemies" then
		return string.format("Defeat enemies: %d of %d", done, goal)
	elseif kind == "Reach a place" then
		return "Find " .. target
	end
	return "Talk to " .. target
end

-- nil: not started. 0 and up: how far. -1: did it, and has the reward.
local function progress(player)
	return player:GetAttribute(QUEST)
end
local function needed()
	return if kind == "Collect" or kind == "Defeat enemies" then goal else 1
end
local function show(player)
	local done = progress(player)
	if done and done >= 0 then
		player:SetAttribute(LINE, if done >= needed() then "Go back to " .. NAME else task_(done))
	else
		player:SetAttribute(LINE, nil)
	end
end
local function advance(player, by)
	local done = progress(player)
	if done and done >= 0 and done < needed() then
		player:SetAttribute(QUEST, math.min(needed(), done + by))
		if done + by >= needed() then
			playSound("Checkpoint", player.Character and player.Character:FindFirstChild("HumanoidRootPart"))
		end
	end
end

local function watch(player)
	giveScreen(player)
	if kind == "None" then
		return
	end
	player:GetAttributeChangedSignal(QUEST):Connect(function()
		show(player)
	end)
	show(player)
	if kind == "Collect" then
		-- Counts what comes in from now on, not what they spend.
		local stat = leaderstat(player, target, 0)
		local last = stat.Value
		stat.Changed:Connect(function(now)
			-- (Saved progress coming back is not collecting.)
			if now > last and player:GetAttribute("RushProgress") ~= "loading" then
				advance(player, now - last)
			end
			last = now
		end)
	elseif kind == "Defeat enemies" then
		local last = player:GetAttribute("RushDefeated") or 0
		player:GetAttributeChangedSignal("RushDefeated"):Connect(function()
			local now = player:GetAttribute("RushDefeated") or 0
			advance(player, math.max(0, now - last))
			last = now
		end)
	elseif kind == "Talk to someone" then
		player:GetAttributeChangedSignal("RushTalkedTo"):Connect(function()
			if player:GetAttribute("RushTalkedTo") == target then
				advance(player, 1)
			end
		end)
	end
end
Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	task.spawn(watch, player)
end
if kind == "Reach a place" then
	local place = workspace:FindFirstChild(target, true)
	if place and not place:IsA("BasePart") then
		place = place:FindFirstChildWhichIsA("BasePart", true)
	end
	if place then
		place.Touched:Connect(function(hit)
			local player = playerFromHit(hit)
			if player then
				advance(player, 1)
			end
		end)
	else
		warn(NAME .. "'s quest: there is no part called \"" .. target .. "\" to find.")
	end
end

-- ── Talking ─────────────────────────────────────────────────────────────────
local BYE = "Bye"
local offers = {} -- player -> what each button does

local function say(player, text, choices)
	local names, acts = {}, {}
	for _, choice in choices do
		if choice[1] ~= "" then
			table.insert(names, choice[1])
			table.insert(acts, choice[2])
		end
	end
	table.insert(names, BYE)
	table.insert(acts, function() end)
	offers[player] = acts
	remote:FireClient(player, part, NAME, text, names)
end

local function greet(player, text)
	local choices = {}
	for i = 1, 2 do
		local ask, reply = setting("Choice" .. i, ""), setting("Answer" .. i, "")
		table.insert(choices, {
			if reply ~= "" then ask else "",
			function()
				greet(player, reply)
			end,
		})
	end
	local done = progress(player)
	if kind ~= "None" and done == nil then
		table.insert(choices, 1, {
			"Can I help?",
			function()
				say(player, setting("QuestText", "Could you help me?"), {
					{
						"Yes, I'll do it",
						function()
							player:SetAttribute(QUEST, 0)
							show(player)
							say(player, "Thank you! " .. task_(0) .. ".", {})
						end,
					},
				})
			end,
		})
	end
	say(player, text or setting("Hello", "Hi there!"), choices)
end

prompt.Triggered:Connect(function(player)
	-- Turns to whoever talks to it.
	local model = part.Parent
	local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
	if root and model:IsA("Model") and model ~= workspace and setting("Turn", true) then
		local middle = part.Position
		local look = Vector3.new(root.Position.X, middle.Y, root.Position.Z)
		if (look - middle).Magnitude > 1 then
			model:PivotTo(CFrame.lookAt(middle, look) * part.CFrame:ToObjectSpace(model:GetPivot()))
		end
	end
	playSound("Click", part)
	player:SetAttribute("RushTalkedTo", nil)
	player:SetAttribute("RushTalkedTo", NAME)
	local done = progress(player)
	if done and done >= needed() then
		local reward = math.floor(setting("Reward", 50))
		if reward > 0 then
			leaderstat(player, setting("Stat", "Coins"), 0).Value += reward
		end
		player:SetAttribute(QUEST, if setting("Again", false) then nil else -1)
		show(player)
		playSound("Win", part)
		say(player, setting("Thanks", "You did it! This is for you."), {})
	elseif done and done >= 0 then
		say(player, task_(done) .. ".", {})
	else
		greet(player)
	end
end)

remote.OnServerEvent:Connect(function(player, about, which)
	local acts = offers[player]
	if about ~= part or not acts or type(which) ~= "number" then
		return
	end
	offers[player] = nil -- one answer to each question
	local act = acts[which]
	if act then
		act()
	end
end)
Players.PlayerRemoving:Connect(function(player)
	offers[player] = nil
end)
