-- Plays "Save Progress" against a data store that fails in the ways Roblox's
-- can. `SOURCE` is the behavior's whole script. Used by a test in behaviors.rs.
local SOURCE = ...

-- ── A tiny world with its own clock ──
local now, waiting = 0, {}
local function resume(co, ...)
	local ok, problem = coroutine.resume(co, ...)
	if not ok then
		error(problem .. "\n" .. debug.traceback(co), 0)
	end
end
local task = {
	spawn = function(f, ...)
		local co = if type(f) == "thread" then f else coroutine.create(f)
		resume(co, ...)
		return co
	end,
	wait = function(seconds)
		table.insert(waiting, { at = now + (seconds or 0.03), co = coroutine.running() })
		return coroutine.yield()
	end,
}
task.delay = function(seconds, f)
	task.spawn(function()
		task.wait(seconds)
		f()
	end)
end
local function run(seconds)
	local stop = now + seconds
	while true do
		local best
		for i, w in waiting do
			if w.at <= stop and (not best or w.at < waiting[best].at) then
				best = i
			end
		end
		if not best then
			break
		end
		local w = table.remove(waiting, best)
		now = math.max(now, w.at)
		resume(w.co, 0)
	end
	now = stop
end

local function event()
	local list = {}
	return {
		Connect = function(_, f)
			table.insert(list, f)
		end,
		fire = function(...)
			for _, f in list do
				task.spawn(f, ...)
			end
		end,
	}
end

-- Something that agrees with everything, for the parts not looked at here.
local function dummy()
	return setmetatable({}, {
		__index = function(t, k)
			if k == "IsA" then
				return function()
					return false
				end
			elseif k == "GetDescendants" or k == "GetChildren" then
				return function()
					return {}
				end
			end
			local f = function()
				return nil
			end
			return f
		end,
	})
end

local function player(name, id)
	local p = { Name = name, UserId = id, Parent = true, attributes = {}, children = {}, ChildAdded = event(), CharacterAdded = event() }
	function p:GetAttribute(k)
		return self.attributes[k]
	end
	local changed = {}
	function p:SetAttribute(k, v)
		self.attributes[k] = v
		if changed[k] then
			changed[k].fire()
		end
	end
	function p:GetAttributeChangedSignal(k)
		changed[k] = changed[k] or event()
		return changed[k]
	end
	function p:GetAttributes()
		return self.attributes
	end
	function p:FindFirstChild(k)
		return self.children[k]
	end
	function p:FindFirstChildOfClass()
		return nil
	end
	return p
end
local function score(p, value)
	local coins = { Name = "Coins", ClassName = "IntValue", Value = value }
	p.children.leaderstats = {
		Name = "leaderstats",
		ChildAdded = event(),
		GetChildren = function()
			return { coins }
		end,
		FindFirstChild = function(_, k)
			return if k == "Coins" then coins else nil
		end,
	}
	return coins
end

local records = {} -- what Roblox keeps, shared by all servers
local broken = false -- every call fails
local writes = 0
local function copy(t)
	if type(t) ~= "table" then
		return t
	end
	local c = {}
	for k, v in t do
		c[k] = copy(v)
	end
	return c
end
local store = {
	UpdateAsync = function(_, key, change)
		task.wait(0.2)
		if broken then
			error("502: API Services rejected request with error", 0)
		end
		local new = change(copy(records[key]))
		if new ~= nil then
			records[key] = copy(new)
			writes += 1
		end
		return new
	end,
}

local server = 0
local function start()
	server += 1
	local id = "server" .. server
	local players = { list = {}, PlayerAdded = event(), PlayerRemoving = event() }
	function players:GetPlayers()
		return self.list
	end
	local closing = {}
	local attributes = {}
	local world = dummy()
	rawset(world, "GetAttribute", function(_, k)
		return attributes[k]
	end)
	rawset(world, "SetAttribute", function(_, k, v)
		attributes[k] = v
	end)
	local services = {
		Players = players,
		DataStoreService = {
			GetDataStore = function()
				return store
			end,
		},
		HttpService = {
			GenerateGUID = function()
				return id
			end,
		},
	}
	local game = {
		GetService = function(_, name)
			return services[name] or dummy()
		end,
		BindToClose = function(_, f)
			table.insert(closing, f)
		end,
	}
	local settings = { Every = 60, SaveName = "1", ShowNote = true, Sound = false }
	local env = setmetatable({
		game = game,
		workspace = world,
		script = {
			Parent = dummy(),
			GetAttribute = function(_, k)
				return settings[k]
			end,
		},
		task = task,
		warn = function() end,
		os = setmetatable({
			time = function()
				return math.floor(1000000 + now)
			end,
			clock = function()
				return now
			end,
		}, { __index = os }),
		Color3 = { fromRGB = function() end, new = function() end },
		Vector3 = { new = function() end },
		Enum = setmetatable({}, { __index = dummy }),
	}, { __index = getfenv(0) })
	local f = assert(loadstring(SOURCE, "save_progress"))
	setfenv(f, env)
	task.spawn(f)
	return {
		join = function(p)
			table.insert(players.list, p)
			players.PlayerAdded.fire(p)
		end,
		leave = function(p)
			table.remove(players.list, table.find(players.list, p))
			p.Parent = nil
			players.PlayerRemoving.fire(p)
		end,
		close = function()
			for _, f in closing do
				task.spawn(f)
			end
		end,
	}
end
local function kept()
	local r = records.player7
	return r and r.stats and r.stats.Coins and r.stats.Coins[2]
end
local function check(ok, what)
	assert(ok, what .. " (kept: " .. tostring(kept()) .. ")")
end

-- 1. Someone plays, leaves, and comes back on another server.
local a = start()
local p = player("Ana", 7)
local coins = score(p, 0)
a.join(p)
run(3)
check(p.attributes.RushProgress == "on", "a new player is saved from the start")
coins.Value = 40
p.attributes.RushItemSword = 35
p.attributes.Unrelated = true
run(70)
check(kept() == 40, "it saves by itself")
coins.Value = 55
a.leave(p)
run(5)
check(kept() == 55 and records.player7.lock == nil, "it saves when they leave, and lets go of the record")
check(records.player7.attributes.RushItemSword == 35 and records.player7.attributes.Unrelated == nil, "only our own things are kept")

local b = start()
p = player("Ana", 7)
coins = score(p, 0)
b.join(p)
coins.Value = 3 -- picked up while it was loading
run(3)
check(coins.Value == 58, "it comes back, and what was earned meanwhile counts too")
b.leave(p)
run(5)
check(kept() == 58, "saved again")

-- 2. Roblox can't be reached while loading: nothing may ever be written over.
broken = true
p = player("Ana", 7)
coins = score(p, 0)
b.join(p)
run(120)
check(p.attributes.RushProgress == "off", "it says that this round isn't saved")
broken = false
local before = writes
coins.Value = 1
run(200)
b.leave(p)
b.close()
run(30)
check(writes == before and kept() == 58, "a failed load never overwrites old progress")

-- 3. Another server still has the record: wait for it, then take what it saved.
local c, d = start(), start()
local old = player("Ana", 7)
local oldCoins = score(old, 0)
c.join(old)
run(3)
oldCoins.Value = 100
p = player("Ana", 7)
coins = score(p, 0)
d.join(p)
run(3)
check(p.attributes.RushProgress == "loading" and coins.Value == 0, "it waits while another server has it")
c.leave(old)
run(20)
check(coins.Value == 100, "then it gets the newest progress, not the old one")

-- 4. A server that lost the record to another one must not write.
local e = start()
local again = player("Ana", 7)
score(again, 0)
e.join(again)
run(200) -- d keeps its lock fresh, so e takes over only at its last try
local holder = records.player7.lock.id
coins.Value = 5000
run(130)
check(records.player7.lock.id == holder and kept() ~= 5000, "whoever lost the record stops saving")

-- 5. The server closes with someone in it.
records, writes = {}, 0
local f = start()
p = player("Ana", 7)
coins = score(p, 0)
f.join(p)
run(3)
coins.Value = 9
f.close()
run(5)
check(kept() == 9 and records.player7.lock == nil, "closing the server saves")

-- 6. A number that can't be saved doesn't take the rest down with it.
p = player("Ana", 7)
coins = score(p, 0)
f = start()
f.join(p)
run(3)
p.attributes.SaveBad = 0 / 0
p.attributes.SaveGood = 4
coins.Value = 12
f.leave(p)
run(5)
check(kept() == 12 and records.player7.attributes.SaveGood == 4 and records.player7.attributes.SaveBad == nil, "endless numbers are left out")

-- 7. Something paid with Robux is saved at once, and only then counts as saved.
records = {}
p = player("Ana", 7)
coins = score(p, 0)
f = start()
f.join(p)
run(3)
coins.Value = 512
p.attributes.RushBought = " receipt1"
p:SetAttribute("RushSaveNow", 1)
run(3)
check(kept() == 512 and p.attributes.RushSavedAt == 1 and records.player7.attributes.RushBought == " receipt1", "a purchase is saved at once")
broken = true
p:SetAttribute("RushSaveNow", 2)
run(20)
check(p.attributes.RushSavedAt == 1, "it doesn't claim a save that failed")
broken = false
coins.Value = 600
p:SetAttribute("RushSaveNow", 3)
p:SetAttribute("RushSaveNow", 4)
run(5)
check(kept() == 600 and p.attributes.RushSavedAt == 4, "and saves again when Roblox is back")
return "ok"
