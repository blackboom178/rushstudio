-- Plays "Robux Item" against purchases that arrive twice, late, or while
-- nothing can be saved. `SOURCE` is the behavior's whole script. Used by a
-- test in behaviors.rs. What must hold: whoever paid gets it, once.
local SOURCE = ...

local now, waiting = 0, {}
local function resume(co, ...)
	local ok, problem = coroutine.resume(co, ...)
	if not ok then
		error(tostring(problem) .. "\n" .. debug.traceback(co), 0)
	end
end
local task = {
	spawn = function(f, ...)
		local co = coroutine.create(f)
		resume(co, ...)
		return co
	end,
	wait = function(seconds)
		table.insert(waiting, { at = now + (seconds or 0.03), co = coroutine.running() })
		return coroutine.yield()
	end,
}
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

local function player(id)
	local p = { UserId = id, Name = "p" .. id, Parent = true, attributes = { RushProgress = "on" }, onSave = nil }
	local stats = { Name = "leaderstats", children = {} }
	function stats:FindFirstChild(name)
		return self.children[name]
	end
	stats.children.Coins = { Value = 0 }
	function p:FindFirstChild(name)
		return if name == "leaderstats" then stats else nil
	end
	function p:FindFirstChildOfClass()
		return nil
	end
	function p:GetAttribute(k)
		return self.attributes[k]
	end
	function p:SetAttribute(k, v)
		self.attributes[k] = v
		if k == "RushSaveNow" and self.onSave then
			self.onSave(v)
		end
	end
	p.coins = function()
		return stats.children.Coins.Value
	end
	return p
end

local function start(settings, saving, studio)
	local market = {
		GetProductInfo = function()
			return { PriceInRobux = 49, IsForSale = true }
		end,
	}
	local list = {}
	local world = { RushSaving = saving, RushSavesAtOnce = saving }
	local sign = { Text = "" }
	local part = {
		FindFirstChild = function(_, name)
			return if name == "Label" then { FindFirstChild = function() return sign end } else nil
		end,
	}
	local prompted
	local env = setmetatable({
		task = task,
		shared = {},
		warn = function() end,
		os = setmetatable({ clock = function() return now end }, { __index = os }),
		script = { Parent = part, GetAttribute = function(_, k) return settings[k] end },
		workspace = { GetAttribute = function(_, k) return world[k] end, GetDescendants = function() return {} end },
		game = {
			GetService = function(_, name)
				if name == "MarketplaceService" then
					return market
				elseif name == "RunService" then
					return { IsStudio = function() return studio == true end }
				elseif name == "Players" then
					return { GetPlayerByUserId = function(_, id) return list[id] end }
				end
				return { AddItem = function() end }
			end,
		},
		Instance = {
			new = function()
				return { Play = function() end, Triggered = { Connect = function(_, f) prompted = f end } }
			end,
		},
		Enum = { ProductPurchaseDecision = { NotProcessedYet = "later", PurchaseGranted = "granted" }, InfoType = { Product = "Product" }, Font = {} },
	}, { __index = getfenv(0) })
	local f = assert(loadstring(SOURCE, "robux_item"))
	setfenv(f, env)
	task.spawn(f)
	local said = {}
	return {
		list = list,
		sign = sign,
		press = function(p)
			task.spawn(prompted, p)
		end,
		sells = market.ProcessReceipt ~= nil,
		market = market,
		buy = function(p, purchase, product)
			said[purchase] = "waiting"
			task.spawn(function()
				said[purchase] = market.ProcessReceipt({ PlayerId = p.UserId, ProductId = product or 777, PurchaseId = purchase })
			end)
		end,
		said = said,
	}
end
local SETTINGS = { Gives = "Coins", ProductId = "777", Amount = 500, Stat = "Coins", ItemName = "", Sound = false }

-- 1. A good purchase: the sign shows Roblox's price, coins arrive after a save.
local s = start(SETTINGS, true)
assert(s.sign.Text == "500 Coins\n49 Robux", s.sign.Text)
local p = player(7)
s.list[7] = p
local saves = 0
p.onSave = function(want)
	saves += 1
	task.spawn(function()
		task.wait(1)
		p.attributes.RushSavedAt = want
	end)
end
s.buy(p, "a")
assert(s.said.a == "waiting" and p.coins() == 500, "it waits for the save before it says yes")
run(2)
assert(s.said.a == "granted" and saves == 1, "granted once it is saved")
s.buy(p, "a")
run(2)
assert(s.said.a == "granted" and p.coins() == 500, "the same purchase again gives nothing twice")
s.buy(p, "b")
run(2)
assert(s.said.b == "granted" and p.coins() == 1000, "a second purchase counts")

-- 2. The save fails: Roblox hears "later", asks again, and it still counts once.
p.onSave = nil
s.buy(p, "c")
run(1)
s.buy(p, "c")
assert(s.said.c == "later", "the same one twice at once")
run(30)
assert(s.said.c == "later" and p.coins() == 1500, "not promised before it is saved")
p.onSave = function(want)
	p.attributes.RushSavedAt = want
end
s.buy(p, "c")
run(1)
assert(s.said.c == "granted" and p.coins() == 1500, "given once in the end")

-- 3. Their progress couldn't load: nothing is given, so nothing gets lost.
p = player(8)
p.attributes.RushProgress = "off"
s.list[8] = p
s.buy(p, "d")
run(1)
assert(s.said.d == "later" and p.coins() == 0, "kept for next time")

-- 4. Nobody there, or not ours.
s.buy({ UserId = 99 }, "e")
s.buy(p, "f", 123)
assert(s.said.e == "later" and s.said.f == "later")

-- 5. A game without "Save progress" still gives what was paid for.
s = start(SETTINGS, nil)
p = player(9)
p.attributes.RushProgress = nil
s.list[9] = p
s.buy(p, "g")
run(1)
assert(s.said.g == "granted" and p.coins() == 500)

-- 6. Pasting the page's address works, and without a number nothing is free on Roblox.
local link = table.clone(SETTINGS)
link.ProductId = "https://create.roblox.com/dashboard/creations/experiences/123/developer-products/777/configure"
s = start(link, nil)
s.list[9] = p
s.buy(p, "h")
run(1)
assert(s.said.h == "granted" and p.coins() == 1000)
local empty = table.clone(SETTINGS)
empty.ProductId = ""
s = start(empty, nil, false)
assert(not s.sells and s.sign.Text == "500 Coins\nSoon", s.sign.Text)
s.press(p)
run(1)
assert(p.coins() == 1000, "not free in the published game")
s = start(empty, nil, true)
s.press(p)
run(1)
assert(p.coins() == 1500 and s.sign.Text == "500 Coins\nFree test", "but free to try while building")
return "ok"
