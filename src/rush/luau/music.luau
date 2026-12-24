-- Tracks from Roblox's own music library: free to use in any Roblox game.
local TRACKS = {
	Happy = 1843404009, -- Happy Song
	Upbeat = 1841461968, -- the track in Roblox's own music tutorial
	Adventure = 9047876673, -- Happy Adventure
	Battle = 1843397155, -- The Fight
	Relaxed = 1848354536, -- Relaxed Scene
	Spooky = 1838645170, -- Haunted House
}

local music = Instance.new("Sound")
music.Name = "RushMusic"
music.Looped = true
music.Parent = game:GetService("SoundService")

local function play()
	local own = string.match(tostring(setting("OwnId", "")), "%d+")
	local id = "rbxassetid://" .. (own or TRACKS[setting("Track", "Happy")] or TRACKS.Happy)
	music.Volume = setting("Volume", 40) / 100
	if music.SoundId ~= id then
		music.SoundId = id
		music:Play()
	end
end
play()
script.AttributeChanged:Connect(play)
