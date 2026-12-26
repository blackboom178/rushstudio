local DataStoreService = game:GetService("DataStoreService")
local HttpService = game:GetService("HttpService")

-- This part only shows where the setting is while you build.
part.Transparency = 1
part.CanCollide = false
part.CanTouch = false
part.CanQuery = false
for _, thing in part:GetDescendants() do
	if thing:IsA("BasePart") then
		thing.Transparency = 1
		thing.CanCollide = false
	elseif thing:IsA("LayerCollector") then
		thing.Enabled = false
	end
end

-- One is enough for a whole game.
if workspace:GetAttribute("RushSaving") then
	return
end
workspace:SetAttribute("RushSaving", true)
-- Pieces that sell for Robux may ask to save at once, see "RushSaveNow".
workspace:SetAttribute("RushSavesAtOnce", true)

local EVERY = math.max(30, setting("Every", 60))
-- Another server that is still saving this player gets this long to finish.
local LOCK = EVERY * 2 + 30
local SERVER = HttpService:GenerateGUID(false)

-- What is kept besides the scores: attributes of the player with these names.
-- In your own scripts, player:SetAttribute("SaveSomething", value) is kept too.
local KEPT = { "Save", "RushCheckpoint", "RushMultiplier", "RushBonusHealth", "RushBonusSpeed", "RushBonusJump", "RushItem", "RushQuest", "RushPet", "RushBought" }
local CLASSES = { IntValue = "number", NumberValue = "number", StringValue = "string", BoolValue = "boolean" }

local store
local function open()
	store = store or DataStoreService:GetDataStore("RushProgress" .. setting("SaveName", "1"))
	return store
end

-- "loading", then "ready", "failed" or "left". Only "ready" is ever saved, so a
-- load that failed can't write over what the player had.
local state = {}
local firstSeen = {}

local function tell(player, words)
	local gui = player:FindFirstChildOfClass("PlayerGui")
	if not gui then
		return
	end
	local screen = Instance.new("ScreenGui")
	screen.Name = "SaveNote"
	screen.ResetOnSpawn = false
	local label = Instance.new("TextLabel")
	label.AnchorPoint = Vector2.new(0.5, 0)
	label.Position = UDim2.new(0.5, 0, 0, 12)
	label.Size = UDim2.new(0.8, 0, 0, 44)
	label.BackgroundColor3 = Color3.fromRGB(20, 22, 28)
	label.BackgroundTransparency = 0.15
	label.TextColor3 = Color3.new(1, 1, 1)
	label.TextWrapped = true
	label.TextSize = 15
	label.Font = Enum.Font.GothamMedium
	label.Text = words
	local round = Instance.new("UICorner")
	round.CornerRadius = UDim.new(0, 14)
	round.Parent = label
	local most = Instance.new("UISizeConstraint")
	most.MaxSize = Vector2.new(460, 60)
	most.Parent = label
	label.Parent = screen
	screen.Parent = gui
	game:GetService("Debris"):AddItem(screen, 7)
end

-- Roblox refuses to save a number that is endless or not a number.
local function keepable(value)
	return type(value) ~= "number" or (value == value and math.abs(value) < math.huge)
end

local function collect(player)
	local stats, attributes = {}, {}
	local folder = player:FindFirstChild("leaderstats")
	for _, value in if folder then folder:GetChildren() else {} do
		local kind = CLASSES[value.ClassName]
		if kind and type(value.Value) == kind and keepable(value.Value) then
			stats[value.Name] = { value.ClassName, value.Value }
		end
	end
	for name, value in player:GetAttributes() do
		for _, start in KEPT do
			if string.sub(name, 1, #start) == start and (type(value) == "number" or type(value) == "string" or type(value) == "boolean") and keepable(value) then
				attributes[name] = value
				break
			end
		end
	end
	return stats, attributes
end

-- Takes the player's record, or nil when that wasn't possible.
local function load(player)
	local why = ""
	for try = 1, 6 do
		local found, busy = nil, false
		local ok, problem = pcall(function()
			open():UpdateAsync("player" .. player.UserId, function(old)
				local record = if type(old) == "table" then old else {}
				found, busy = nil, false
				local lock = record.lock
				if lock and lock.id ~= SERVER and os.time() - lock.at < LOCK and try < 6 then
					busy = true
					return nil
				end
				record.lock = { id = SERVER, at = os.time() }
				found = record
				return record
			end)
		end)
		if ok and found then
			return found
		end
		if not ok then
			why = tostring(problem)
			if string.find(why, "publish", 1, true) or string.find(why, "API", 1, true) or string.find(why, "403", 1, true) then
				break -- waiting won't help
			end
		elseif busy then
			why = "another server still had it"
		end
		if player.Parent == nil then
			return nil, why
		end
		task.wait(try * 2)
	end
	return nil, why
end

local function write(player, leaving, stats, attributes)
	for try = 1, 3 do
		local lost = false
		local ok, problem = pcall(function()
			open():UpdateAsync("player" .. player.UserId, function(old)
				-- Someone else holds the record now: theirs is newer.
				if type(old) ~= "table" or not old.lock or old.lock.id ~= SERVER then
					lost = true
					return nil
				end
				lost = false
				old.stats = stats
				old.attributes = attributes
				old.lock = if leaving then nil else { id = SERVER, at = os.time() }
				return old
			end)
		end)
		if ok then
			if lost then
				state[player] = "failed"
			end
			return not lost
		end
		warn("Save progress: try " .. try .. " for " .. player.Name .. " failed: " .. tostring(problem))
		task.wait(try)
	end
	return false
end

-- True once Roblox has it. One at a time for each player, or an older save could
-- land on top of a newer one.
local saving = {}
local function save(player, leaving)
	if state[player] ~= "ready" then
		return false
	end
	-- Roblox empties a player who left, so what they had is read right now.
	local stats, attributes = collect(player)
	if leaving then
		state[player] = "left"
	end
	while saving[player] do
		task.wait(0.1)
	end
	if not leaving then
		if state[player] ~= "ready" then
			return false
		end
		stats, attributes = collect(player)
	end
	saving[player] = true
	local ok = write(player, leaving, stats, attributes)
	saving[player] = nil
	return ok
end

-- Gives a record back without changing it.
local function release(player)
	pcall(function()
		open():UpdateAsync("player" .. player.UserId, function(old)
			if type(old) ~= "table" or not old.lock or old.lock.id ~= SERVER then
				return nil
			end
			old.lock = nil
			return old
		end)
	end)
end

local function apply(player, record)
	-- The game's own scripts set up their scores first.
	for _ = 1, 10 do
		if player:FindFirstChild("leaderstats") then
			break
		end
		task.wait(0.1)
	end
	for name, saved in record.stats or {} do
		local folder = player:FindFirstChild("leaderstats")
		if not folder then
			folder = Instance.new("Folder")
			folder.Name = "leaderstats"
			folder.Parent = player
		end
		local value = folder:FindFirstChild(name)
		if not value and CLASSES[saved[1]] then
			value = Instance.new(saved[1])
			value.Name = name
			value.Parent = folder
			firstSeen[value] = nil
		end
		if value and type(value.Value) == type(saved[2]) then
			-- Whatever they earned while this was loading counts too.
			local earned = if type(saved[2]) == "number" and firstSeen[value] then value.Value - firstSeen[value] else 0
			value.Value = if type(saved[2]) == "number" then saved[2] + earned else saved[2]
		end
	end
	for name, value in record.attributes or {} do
		player:SetAttribute(name, value)
	end

	-- Hand things back.
	local character = player.Character
	local humanoid = character and character:FindFirstChildOfClass("Humanoid")
	for kind, name in BONUS do
		local amount = player:GetAttribute(name) or 0
		if humanoid and amount ~= 0 then
			wearBonus(humanoid, kind, amount)
		end
	end
	keepBonuses(player)
	for kind in WEAPONS do
		local power = player:GetAttribute("RushItem" .. kind)
		if power then
			giveWeapon(player, kind, power, RANGE[kind])
			keepWeapon(player, kind, power, RANGE[kind])
		end
	end
	local stage = player:GetAttribute("RushCheckpoint")
	if stage and character then
		for _, thing in workspace:GetDescendants() do
			if thing:IsA("Script") and thing:GetAttribute("RushBehavior") == "checkpoint" and math.floor(thing:GetAttribute("Stage") or 1) == stage then
				character:PivotTo(thing.Parent.CFrame + Vector3.new(0, thing.Parent.Size.Y / 2 + 3, 0))
				break
			end
		end
	end
end

local function joined(player)
	if state[player] then
		return
	end
	state[player] = "loading"
	player:SetAttribute("RushProgress", "loading")
	local function watch(folder)
		for _, value in folder:GetChildren() do
			if CLASSES[value.ClassName] then
				firstSeen[value] = value.Value
			end
		end
		folder.ChildAdded:Connect(function(value)
			if CLASSES[value.ClassName] and state[player] == "loading" then
				firstSeen[value] = value.Value
			end
		end)
	end
	local stats = player:FindFirstChild("leaderstats")
	if stats then
		watch(stats)
	end
	player.ChildAdded:Connect(function(child)
		if child.Name == "leaderstats" then
			watch(child)
		end
	end)

	local record, why = load(player)
	if record and player.Parent then
		apply(player, record)
	end
	if player.Parent == nil then
		-- Came and went: the record stays as it was.
		state[player] = nil
		if record then
			release(player)
		end
		return
	end
	if not record then
		state[player] = "failed"
		player:SetAttribute("RushProgress", "off")
		warn("Save progress: nothing is saved for " .. player.Name .. " this time, so their old progress stays safe. " .. (why or ""))
		if string.find(why or "", "publish", 1, true) then
			warn("Save progress: it starts working once the game is published to Roblox.")
		else
			tell(player, "Your progress couldn't load. It is safe, but this round won't be saved.")
		end
		return
	end
	state[player] = "ready"
	player:SetAttribute("RushProgress", "on")
	if setting("ShowNote", true) and record.stats then
		tell(player, "Welcome back! Your progress is here.")
	end
	player:GetAttributeChangedSignal("RushSaveNow"):Connect(function()
		local want = player:GetAttribute("RushSaveNow")
		if save(player, false) and player.Parent then
			player:SetAttribute("RushSavedAt", math.max(want, player:GetAttribute("RushSavedAt") or 0))
		end
	end)
	while state[player] == "ready" do
		task.wait(EVERY)
		if state[player] == "ready" and player.Parent then
			save(player, false)
		end
	end
end

Players.PlayerAdded:Connect(joined)
for _, player in Players:GetPlayers() do
	task.spawn(joined, player)
end
Players.PlayerRemoving:Connect(function(player)
	save(player, true)
	state[player] = nil
end)
-- The server is closing: everyone at once, and it waits for them.
game:BindToClose(function()
	local left = 0
	for player in table.clone(state) do
		left += 1
		task.spawn(function()
			save(player, true)
			left -= 1
		end)
	end
	local until_ = os.clock() + 25
	while (left > 0 or next(saving)) and os.clock() < until_ do
		task.wait(0.1)
	end
end)
