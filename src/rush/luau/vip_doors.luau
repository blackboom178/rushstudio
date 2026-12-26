-- Doors for players with a game pass. They stay shut for everyone else: this
-- opens them on this player's own device only.
local CollectionService = game:GetService("CollectionService")
local player = game:GetService("Players").LocalPlayer

while true do
	for _, door in CollectionService:GetTagged("RushDoor") do
		local which = door:GetAttribute("RushDoor")
		if which and player:GetAttribute("RushPass" .. which) and door.CanCollide then
			door.CanCollide = false
			door.LocalTransparencyModifier = 0.5
		end
	end
	task.wait(0.5)
end
