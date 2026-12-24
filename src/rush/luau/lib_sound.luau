
-- Sounds that are part of every Roblox client, so they need no upload.
-- Name = { id, speed, volume }
local SOUNDS = {
	Coin = { "rbxasset://sounds/electronicpingshort.mp3", 1.35, 0.5 },
	Win = { "rbxasset://sounds/victory.mp3", 1, 0.7 },
	Hurt = { "rbxasset://sounds/hit.mp3", 1, 0.6 },
	Jump = { "rbxasset://sounds/Short spring sound.wav", 1, 0.6 },
	Boost = { "rbxasset://sounds/Rocket whoosh 01.wav", 1.2, 0.5 },
	Checkpoint = { "rbxasset://sounds/electronicpingshort.mp3", 0.9, 0.6 },
	Click = { "rbxasset://sounds/switch.mp3", 1, 0.6 },
	Buy = { "rbxassetid://127645268874265", 1, 0.6 },
	Swing = { "rbxasset://sounds/swordslash.mp3", 1, 0.6 },
	Draw = { "rbxasset://sounds/unsheath.mp3", 1, 0.5 },
	Smash = { "rbxasset://sounds/collide.mp3", 0.9, 0.6 },
	Shoot = { "rbxasset://sounds/paintball.wav", 1.1, 0.5 },
	Squish = { "rbxasset://sounds/splat.mp3", 1.1, 0.5 },
	Pop = { "rbxasset://sounds/splat.mp3", 0.7, 0.7 },
	Heal = { "rbxasset://sounds/electronicpingshort.mp3", 0.6, 0.6 },
}

local function playSound(name, where)
	if not setting("Sound", true) then
		return
	end
	local info = SOUNDS[name]
	local sound = Instance.new("Sound")
	sound.SoundId = info[1]
	sound.PlaybackSpeed = info[2]
	sound.Volume = info[3]
	sound.RollOffMaxDistance = 90
	sound.Parent = where or part
	sound:Play()
	game:GetService("Debris"):AddItem(sound, 4)
end
