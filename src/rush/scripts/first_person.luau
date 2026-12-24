-- First person: players see through the character's eyes.
-- Goes into StarterPlayerScripts.
local player = game:GetService("Players").LocalPlayer

player.CameraMode = Enum.CameraMode.LockFirstPerson

-- To let them zoom out again, for example in a menu:
-- player.CameraMode = Enum.CameraMode.Classic
