-- Playlist: plays songs one after another for everyone.
-- Goes into ServerScriptService. Use sounds you made or may use: put their
-- numbers here. Roblox plays only sounds your account can use.
local SoundService = game:GetService("SoundService")

local SONGS = { 1843404009, 9047876673, 1848354536 } -- from Roblox's own free music
local VOLUME = 0.4

local sound = Instance.new("Sound")
sound.Name = "Playlist"
sound.Volume = VOLUME
sound.Parent = SoundService

local n = 0
while true do
	n = n % #SONGS + 1
	sound.SoundId = "rbxassetid://" .. SONGS[n]
	sound:Play()
	-- A song that can't load has no length: go on after a moment.
	task.wait(5)
	while sound.IsPlaying and sound.TimeLength > 0 do
		task.wait(1)
	end
end
