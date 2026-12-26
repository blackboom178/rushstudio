-- One runs the whole game.
if workspace:GetAttribute("RushRounds") then
	warn("Rounds: there is one in this game already, so this one does nothing.")
	return
end
workspace:SetAttribute("RushRounds", true)

local WAYS = { ["Last one standing"] = "Last one standing wins!", ["Stay alive"] = "Stay alive!", ["Most points"] = "Get the most!", ["First to the goal"] = "Run to the goal!" }
local way = setting("Win", "Last one standing")

-- Everyone's screen reads these two: a line that stays, and a big one that goes.
local function say(words)
	workspace:SetAttribute("Round", words)
end
local shouts = 0
local function shout(words)
	shouts += 1
	workspace:SetAttribute("RoundShout", shouts .. " " .. words)
end

local function giveScreen(player)
	local gui = player:WaitForChild("PlayerGui", 10)
	if not gui or gui:FindFirstChild("RushRounds") then
		return
	end
	local screen = Instance.new("ScreenGui")
	screen.Name = "RushRounds"
	screen.ResetOnSpawn = false
	screen.DisplayOrder = 4
	local code = script:WaitForChild("Screen"):Clone()
	code.Enabled = true
	code.Parent = screen
	screen.Parent = gui
end

local function called(name)
	local list = {}
	for _, thing in workspace:GetDescendants() do
		if thing.Name == name and thing:IsA("BasePart") then
			table.insert(list, thing)
		end
	end
	return list
end

local function living(player)
	local humanoid = player.Character and player.Character:FindFirstChildOfClass("Humanoid")
	local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
	return if player.Parent and humanoid and root and humanoid.Health > 0 then humanoid else nil
end

-- On top of a part, a little apart from each other.
local function putOn(player, place, i)
	local humanoid = living(player)
	if humanoid then
		humanoid.Sit = false
		local size, turned = place.Size, place.CFrame
		local round = place:IsA("Part") and place.Shape == Enum.PartType.Cylinder
		local wide = math.max(0, (if round then math.min(size.Y, size.Z) else math.min(size.X, size.Z)) / 2 - 2)
		local turn, out = i * 2.4, wide * (0.3 + (i % 5) * 0.14)
		local tall = math.abs(turned.RightVector.Y) * size.X + math.abs(turned.UpVector.Y) * size.Y + math.abs(turned.LookVector.Y) * size.Z
		local up = tall / 2 + 3.2
		player.Character:PivotTo(CFrame.new(place.Position + Vector3.new(math.cos(turn) * out, up, math.sin(turn) * out)))
		player.Character.HumanoidRootPart.AssemblyLinearVelocity = Vector3.zero
	end
end

local playing = {} -- player -> their character, while they are in the round
local starts = {}

-- Whoever joins or comes back waits at this pad, or goes on when nobody is out.
local function appeared(player, character)
	character:WaitForChild("HumanoidRootPart", 10)
	task.wait(0.2)
	if #starts == 0 or player.Character ~= character then
		return
	end
	if playing[player] and (way == "Most points" or way == "First to the goal") then
		putOn(player, starts[math.random(#starts)], 0)
	elseif not playing[player] then
		putOn(player, part, player.UserId % 7)
	end
end
local function joined(player)
	task.spawn(giveScreen, player)
	if setting("Reward", 10) > 0 then
		leaderstat(player, setting("Stat", "Coins"), 0)
	end
	leaderstat(player, setting("WinsStat", "Wins"), 0)
	player.CharacterAdded:Connect(function(character)
		appeared(player, character)
	end)
	if player.Character then
		appeared(player, player.Character)
	end
end
Players.PlayerRemoving:Connect(function(player)
	playing[player] = nil
end)

local function points(player)
	local stats = player:FindFirstChild("leaderstats")
	local value = stats and stats:FindFirstChild(setting("Points", "Coins"))
	return if value and type(value.Value) == "number" then value.Value else 0
end

local function names(list)
	if #list == 0 then
		return "Nobody won this time"
	elseif #list > 3 then
		return #list .. " players won!"
	end
	local out = {}
	for _, player in list do
		table.insert(out, player.DisplayName)
	end
	return table.concat(out, " and ") .. " won!"
end

local function count()
	local n = 0
	for player in playing do
		n += 1
	end
	return n
end

local function playOne()
	way = setting("Win", "Last one standing")
	local before, falls = {}, {}
	local first = nil
	starts = called(setting("Start", "Round start"))
	local out = way == "Last one standing" or way == "Stay alive"
	table.clear(playing)
	for i, player in Players:GetPlayers() do
		local humanoid = living(player)
		if humanoid then
			playing[player] = player.Character
			before[player] = points(player)
			humanoid.Health = humanoid.MaxHealth
			if #starts > 0 then
				putOn(player, starts[(i - 1) % #starts + 1], (i - 1) // #starts)
			end
		end
	end
	if way == "First to the goal" then
		for _, goal in called(setting("Goal", "Round goal")) do
			table.insert(falls, goal.Touched:Connect(function(hit)
				local player = playerFromHit(hit)
				if player and playing[player] and not first then
					first = player
				end
			end))
		end
	end
	local many = count()
	shout(WAYS[way] or "Go!")
	playSound("Checkpoint")

	local ends = os.clock() + setting("Length", 90)
	while os.clock() < ends and not first do
		if out then
			-- Whoever fell, or came back as someone new, watches from the lobby.
			for player, character in table.clone(playing) do
				if player.Character ~= character or not living(player) then
					playing[player] = nil
				end
			end
		end
		local left, still = math.ceil(ends - os.clock()), count()
		say(if out and many > 1 then left .. " s, " .. still .. " left" else left .. " s")
		if still == 0 or (way == "Last one standing" and many > 1 and still == 1) then
			break
		end
		task.wait(0.2)
	end
	for _, connection in falls do
		connection:Disconnect()
	end

	local winners = {}
	if way == "First to the goal" then
		winners = { first }
	elseif way == "Most points" then
		local best = 1
		for player in playing do
			local got = points(player) - before[player]
			if got > best then
				best, winners = got, { player }
			elseif got == best then
				table.insert(winners, player)
			end
		end
	else
		for player in playing do
			table.insert(winners, player)
		end
	end
	for _, player in winners do
		leaderstat(player, setting("WinsStat", "Wins"), 0).Value += 1
		if setting("Reward", 10) > 0 then
			leaderstat(player, setting("Stat", "Coins"), 0).Value += math.floor(setting("Reward", 10))
		end
	end
	say(names(winners))
	shout(names(winners))
	playSound(if #winners > 0 then "Win" else "Hurt")
	task.wait(4)

	local all = {}
	for player in playing do
		table.insert(all, player)
	end
	table.clear(playing)
	if #starts > 0 then
		for i, player in all do
			putOn(player, part, i)
		end
	end
end

starts = called(setting("Start", "Round start"))
Players.PlayerAdded:Connect(joined)
for _, player in Players:GetPlayers() do
	task.spawn(joined, player)
end

while script.Parent do
	local need = math.floor(setting("Needed", 1))
	local left = math.floor(setting("Break", 10))
	while left > 0 do
		local here = #Players:GetPlayers()
		if here < need then
			left = math.floor(setting("Break", 10))
			say(if need - here == 1 then "Waiting for 1 more player" else "Waiting for " .. need - here .. " more players")
		else
			say("Next round in " .. left)
			if left <= 3 then
				playSound("Click")
			end
			left -= 1
		end
		task.wait(1)
	end
	playOne()
end
