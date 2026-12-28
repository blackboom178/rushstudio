-- Moves this character by turning its joints, so there is nothing to upload
-- to Roblox. It works on Roblox rigs (R6 and R15) and on the characters made
-- of blocks that come with RushStudio.
local RunService = game:GetService("RunService")
local model = part:FindFirstAncestorOfClass("Model") or part
local humanoid = model:FindFirstChildOfClass("Humanoid")
local which, when, speed = setting("Animation", "Wave"), setting("When", "Always"), setting("Speed", 1)

-- What moves: { apply = how to turn it, ... } for each piece of the body.
local limbs = {}
local home = nil -- where a character of blocks stands
local legs = 2 -- how long its legs are

-- Rigs: one Motor6D for each joint. Turning C0 is enough for everyone to see.
local JOINTS = {
	["Right Shoulder"] = "ArmR", ["Left Shoulder"] = "ArmL", ["Right Hip"] = "LegR", ["Left Hip"] = "LegL",
	RightShoulder = "ArmR", LeftShoulder = "ArmL", RightHip = "LegR", LeftHip = "LegL",
	RightElbow = "ElbowR", LeftElbow = "ElbowL", RightKnee = "KneeR", LeftKnee = "KneeL",
	Neck = "Head", Waist = "Chest", Root = "Root", RootJoint = "Root", ["Root Joint"] = "Root", ["Root Hip"] = "Root",
}
for _, joint in model:GetDescendants() do
	local name = joint:IsA("Motor6D") and JOINTS[joint.Name]
	if name then
		local rest = joint.C0
		limbs[name] = function(turn, move)
			joint.C0 = CFrame.new(rest.Position + (move or Vector3.zero)) * turn * (rest - rest.Position)
		end
	end
end
if limbs.LegR and limbs.KneeR then
	local leg = model:FindFirstChild("RightUpperLeg")
	legs = if leg then leg.Size.Y * 2 else 2
end

-- Blocks: found by where they are around the body.
if not limbs.ArmR then
	local body = model:FindFirstChild("Body") or part
	home = body.CFrame
	local size = body.Size
	local groups = { ArmR = {}, ArmL = {}, LegR = {}, LegL = {}, Head = {}, Body = {} }
	for _, p in model:GetDescendants() do
		if p:IsA("BasePart") then
			p.Anchored = true
			local at = home:ToObjectSpace(p.CFrame)
			local x, y = at.Position.X, at.Position.Y
			local name = "Body"
			if math.abs(x) > size.X * 0.55 then
				name = if x > 0 then "ArmR" else "ArmL"
			elseif y > size.Y * 0.55 then
				name = "Head"
			elseif y < -size.Y * 0.6 and math.abs(x) > 0.2 and p.Size.X < size.X * 0.7 then
				name = if x > 0 then "LegR" else "LegL"
			end
			table.insert(groups[name], { part = p, at = at })
		end
	end
	local ends = {
		ArmR = Vector3.new(size.X * 0.7, size.Y * 0.42, 0), ArmL = Vector3.new(-size.X * 0.7, size.Y * 0.42, 0),
		LegR = Vector3.new(size.X * 0.25, -size.Y * 0.5, 0), LegL = Vector3.new(-size.X * 0.25, -size.Y * 0.5, 0),
		Head = Vector3.new(0, size.Y * 0.55, 0), Body = Vector3.zero,
	}
	local whole = home
	limbs.Root = function(turn, move)
		whole = home * CFrame.new(move or Vector3.zero) * turn
	end
	for name, list in groups do
		if #list > 0 then
			local joint = CFrame.new(ends[name])
			local back = joint:Inverse()
			limbs[name] = function(turn)
				for _, piece in list do
					piece.part.CFrame = whole * joint * turn * back * piece.at
				end
			end
		end
	end
	legs = 2
end

local function turn(name, x, y, z, move)
	local limb = limbs[name]
	if limb then
		limb(CFrame.Angles(math.rad(x), math.rad(y), math.rad(z)), move)
	end
end

local function between(a, b, k)
	k = math.clamp(k, 0, 1)
	return a + (b - a) * k * k * (3 - 2 * k)
end

-- One moment of each animation. `t` counts seconds; positive x lifts a limb
-- forwards, z lifts it sideways.
local POSES = {}

function POSES.Rest()
	for _, name in { "Root", "Body", "Chest", "Head", "ArmR", "ArmL", "ElbowR", "ElbowL", "LegR", "LegL", "KneeR", "KneeL" } do
		turn(name, 0, 0, 0)
	end
end

function POSES.Wave(t)
	local up = between(0, 1, t * 3)
	turn("Root", 0, 0, 1.5 * math.sin(t * 2), Vector3.zero)
	turn("Body", 0, 0, 0)
	turn("Head", 0, 0, -7 * up)
	turn("ArmR", 0, 0, (152 + 16 * math.sin(t * 9)) * up)
	turn("ElbowR", 0, 0, (10 + 22 * math.sin(t * 9 - 0.6)) * up)
	turn("ArmL", 0, 0, -6 - 2 * math.sin(t * 2))
	turn("LegR", 0, 0, 0)
	turn("LegL", 0, 0, 0)
end

function POSES.Dance(t)
	local beat = t * 6
	local s, c = math.sin(beat), math.cos(beat)
	turn("Root", 0, 16 * math.sin(beat / 2), 4 * s, Vector3.new(0.25 * s, 0.22 * math.abs(c), 0))
	turn("Body", 0, 0, 0)
	turn("Chest", 0, -10 * math.sin(beat / 2), -6 * s)
	turn("Head", 6 * math.abs(s), 0, -8 * s)
	turn("ArmR", 100 + 55 * s, 0, 22)
	turn("ArmL", 100 - 55 * s, 0, -22)
	turn("ElbowR", 40 + 30 * c, 0, 0)
	turn("ElbowL", 40 - 30 * c, 0, 0)
	turn("LegR", 16 * s, 0, 5)
	turn("LegL", -16 * s, 0, -5)
	turn("KneeR", -14 * math.max(0, s), 0, 0)
	turn("KneeL", -14 * math.max(0, -s), 0, 0)
end

function POSES.Sit(t)
	local down = between(0, 1, t * 2.5)
	local breath = math.sin(t * 1.8)
	turn("Root", 0, 0, 0, Vector3.new(0, -legs * 0.72 * down, 0))
	turn("Body", 0, 0, 0)
	turn("Chest", 1.5 * breath, 0, 0)
	turn("Head", 2 * breath, 10 * math.sin(t * 0.5) * down, 0)
	turn("ArmR", (34 + 2 * breath) * down, 0, 4)
	turn("ArmL", (34 + 2 * breath) * down, 0, -4)
	turn("LegR", 86 * down, 0, 5 * down)
	turn("LegL", 86 * down, 0, -5 * down)
	turn("KneeR", -82 * down, 0, 0)
	turn("KneeL", -82 * down, 0, 0)
end

function POSES.Attack(t)
	-- Lift, strike, hold, come back.
	local k = t % 1.25
	local lift = between(0, 1, k / 0.38) - between(0, 1, (k - 0.42) / 0.13)
	local hit = between(0, 1, (k - 0.42) / 0.13) - between(0, 1, (k - 0.78) / 0.4)
	turn("Root", -7 * hit, 22 * lift - 26 * hit, 0, Vector3.new(0, 0, -0.5 * hit))
	turn("Body", 0, 0, 0)
	turn("Head", 0, -14 * lift + 16 * hit, 0)
	turn("ArmR", 8 + 158 * lift + 58 * hit, 0, 10 * lift - 12 * hit)
	turn("ElbowR", 14 + 46 * lift, 0, 0)
	turn("ArmL", 24 * lift - 30 * hit, 0, -14)
	turn("ElbowL", 34, 0, 0)
	turn("LegR", -14 * hit, 0, 3)
	turn("LegL", 20 * hit, 0, -3)
	turn("KneeL", -12 * hit, 0, 0)
end

local pose = POSES[which] or POSES.Wave
local playing, started = when == "Always", 0

local function nearest()
	local best = math.huge
	for _, player in Players:GetPlayers() do
		local root = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
		if root then
			best = math.min(best, (root.Position - part.Position).Magnitude)
		end
	end
	return best
end

if when == "When tapped" then
	local prompt = Instance.new("ProximityPrompt")
	prompt.ActionText = which
	prompt.ObjectText = if model == part then "" else model.Name
	prompt.MaxActivationDistance = 12
	prompt.RequiresLineOfSight = false
	-- Under "Talk", when this character does that too.
	prompt.UIOffset = Vector2.new(0, if part:FindFirstChildOfClass("ProximityPrompt") or part:FindFirstChild("Rush_TalkingCharacter") then 80 else 0)
	prompt.KeyboardKeyCode = Enum.KeyCode.F
	prompt.Parent = part
	prompt.Triggered:Connect(function()
		playing = not playing
	end)
end

local clock, look, last, awake = 0, 0, 0, true
RunService.Heartbeat:Connect(function(dt)
	clock += dt
	if clock > look then
		look = clock + 0.4
		local distance = nearest()
		if when == "When someone is near" then
			playing = distance < setting("Near", 14)
		end
		-- Nobody close enough to see it: rest.
		awake = distance < 260
	end
	-- Twenty-five times a second is smooth, and easy on phones.
	if not awake or clock - last < 0.04 or (humanoid and humanoid.Health <= 0) then
		return
	end
	last = clock
	if playing then
		if started == 0 then
			started = clock
		end
		pose((clock - started) * speed)
	elseif started ~= 0 then
		started = 0
		POSES.Rest()
	end
end)
