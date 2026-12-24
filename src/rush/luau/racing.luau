-- Racing (RushStudio template)
-- Sit in a kart to drive. Pass the gates in order; the start line counts laps.
-- Settings are this script's Attributes: Laps, TopSpeed, Acceleration, Turning.

local Players = game:GetService("Players")
local RunService = game:GetService("RunService")

local function setting(name, default)
	local v = script:GetAttribute(name)
	return if v == nil then default else v
end
--@sounds

local track = workspace:WaitForChild("Track")
local gates = {}
for _, gate in track:WaitForChild("Gates"):GetChildren() do
	gates[gate:GetAttribute("Order")] = gate
end

local function stat(player, name, class)
	local stats = player:FindFirstChild("leaderstats")
	if not stats then
		stats = Instance.new("Folder")
		stats.Name = "leaderstats"
		stats.Parent = player
	end
	local v = stats:FindFirstChild(name)
	if not v then
		v = Instance.new(class or "IntValue")
		v.Name = name
		v.Parent = stats
	end
	return v
end

local runs = {}
local function join(player)
	runs[player] = { next = 1, lap = 0, started = nil }
	stat(player, "Lap")
	stat(player, "Best", "StringValue").Value = "-"
end
Players.PlayerAdded:Connect(join)
for _, player in Players:GetPlayers() do
	join(player)
end
Players.PlayerRemoving:Connect(function(player)
	runs[player] = nil
end)

local function announce(player, text)
	player:SetAttribute("RaceMessage", text)
	player:SetAttribute("RaceMessageAt", os.clock())
end

local function pass(player, order, gate)
	local run = runs[player]
	if not run or order ~= run.next then
		return
	end
	if order == 1 then
		if run.lap > 0 and run.lap >= setting("Laps", 3) then
			local seconds = os.clock() - run.started
			if not run.best or seconds < run.best then
				run.best = seconds
				stat(player, "Best", "StringValue").Value = string.format("%.2f s", seconds)
			end
			announce(player, string.format("Finished in %.2f s", seconds))
			playSound("Win", gate)
			run.lap = 0
		end
		if run.lap == 0 then
			run.started = os.clock()
		end
		run.lap += 1
		stat(player, "Lap").Value = run.lap
		announce(player, "Lap " .. run.lap .. " of " .. setting("Laps", 3))
	end
	playSound("Checkpoint", gate)
	run.next = order % #gates + 1
end

for order, gate in gates do
	gate.Touched:Connect(function(hit)
		local kart = hit:FindFirstAncestorOfClass("Model")
		local seat = kart and kart:FindFirstChildOfClass("VehicleSeat")
		local character = if seat and seat.Occupant then seat.Occupant.Parent else kart
		local player = character and Players:GetPlayerFromCharacter(character)
		if player then
			pass(player, order, gate)
		end
	end)
end

-- Arcade driving: the server steers each kart from its seat's input.
local function drive(kart)
	local seat = kart:WaitForChild("Seat")
	local home = kart:GetPivot()
	local speed = 0
	local idle = 0
	RunService.Heartbeat:Connect(function(dt)
		if not seat.Occupant then
			speed = 0
			idle += dt
			if idle > 12 and (seat.Position - home.Position).Magnitude > 6 then
				kart:PivotTo(home)
				seat.AssemblyLinearVelocity = Vector3.zero
				seat.AssemblyAngularVelocity = Vector3.zero
				idle = 0
			end
			return
		end
		idle = 0
		local top = setting("TopSpeed", 85)
		local want = seat.ThrottleFloat * (if seat.ThrottleFloat < 0 then top * 0.35 else top)
		local rate = setting("Acceleration", 45) * (if math.abs(want) < math.abs(speed) then 1.6 else 1)
		speed += math.clamp(want - speed, -rate * dt, rate * dt)
		local look = seat.CFrame.LookVector
		local flat = Vector3.new(look.X, 0, look.Z)
		if flat.Magnitude > 0.1 then
			flat = flat.Unit
			local fall = math.min(seat.AssemblyLinearVelocity.Y, 4)
			seat.AssemblyLinearVelocity = flat * speed + Vector3.new(0, fall, 0)
			local grip = math.clamp(math.abs(speed) / 18, 0, 1) * (if speed < 0 then -1 else 1)
			seat.AssemblyAngularVelocity = Vector3.new(0, -seat.SteerFloat * setting("Turning", 1.9) * grip, 0)
		end
		if seat.Position.Y < -30 then
			kart:PivotTo(home)
		end
	end)
end

for _, kart in workspace:WaitForChild("Karts"):GetChildren() do
	task.spawn(drive, kart)
end
