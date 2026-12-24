-- Save scores: keeps everything in leaderstats for next time.
-- Goes into ServerScriptService. On Roblox it works once the game is published.
-- (Use this or the "Save Progress" behavior, not both.)
local DataStoreService = game:GetService("DataStoreService")
local Players = game:GetService("Players")

local store = DataStoreService:GetDataStore("Scores1") -- a new name starts everyone from zero
local EVERY = 120 -- seconds between saves

-- Only players whose scores loaded are ever saved. A failed load must not
-- write zeros over what they had.
local loaded = {}

local function key(player)
	return "player" .. player.UserId
end

local function load(player)
	local stats = player:WaitForChild("leaderstats", 10)
	if not stats then
		return
	end
	for try = 1, 3 do
		local ok, saved = pcall(store.GetAsync, store, key(player))
		if ok then
			for name, value in saved or {} do
				local score = stats:FindFirstChild(name)
				if score then
					score.Value = value
				end
			end
			loaded[player] = true
			return
		end
		warn("Could not load " .. player.Name .. "'s scores: " .. tostring(saved))
		task.wait(try * 2)
	end
end

local function save(player)
	local stats = player:FindFirstChild("leaderstats")
	if not loaded[player] or not stats then
		return
	end
	local scores = {}
	for _, score in stats:GetChildren() do
		if score:IsA("ValueBase") then
			scores[score.Name] = score.Value
		end
	end
	local ok, problem = pcall(store.UpdateAsync, store, key(player), function()
		return scores
	end)
	if not ok then
		warn("Could not save " .. player.Name .. "'s scores: " .. tostring(problem))
	end
end

Players.PlayerAdded:Connect(load)
for _, player in Players:GetPlayers() do
	task.spawn(load, player)
end
Players.PlayerRemoving:Connect(function(player)
	save(player)
	loaded[player] = nil
end)
game:BindToClose(function()
	for _, player in Players:GetPlayers() do
		save(player)
	end
end)

while true do
	task.wait(EVERY)
	for _, player in Players:GetPlayers() do
		save(player)
	end
end
