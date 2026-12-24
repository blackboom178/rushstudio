local ReplicatedStorage = game:GetService("ReplicatedStorage")

local function open(player)
	local remote = ReplicatedStorage:FindFirstChild("RushScreens")
	if remote then
		remote:FireClient(player, "open", setting("Screen", "Shop"))
	else
		warn("Open Screen: make a screen first, with the screen maker.")
	end
	playSound("Click", part)
end

if setting("How", "Walk onto it") == "Press a button" then
	local prompt = Instance.new("ProximityPrompt")
	prompt.ActionText = "Open"
	prompt.ObjectText = setting("Screen", "Shop")
	prompt.MaxActivationDistance = 10
	prompt.RequiresLineOfSight = false
	prompt.Parent = part
	prompt.Triggered:Connect(open)
else
	-- Once each time they step on it.
	local on = {}
	part.Touched:Connect(function(hit)
		local player = playerFromHit(hit)
		if player and not on[player] then
			on[player] = true
			open(player)
			while player.Parent do
				task.wait(0.5)
				local body = player.Character and player.Character:FindFirstChild("HumanoidRootPart")
				if not body or (body.Position - part.Position).Magnitude > part.Size.Magnitude / 2 + 5 then
					break
				end
			end
			on[player] = nil
		end
	end)
end
