//! How strong the creatures of each level are. Written by `examples/balance.rs`, not by hand.

#[rustfmt::skip]
pub const STRENGTHS: [f32; 50] = [
    0.544, // 1 First Contact
    0.643, // 2 Quick Feet
    0.878, // 3 Open Ground
    0.708, // 4 The Swarm
    0.780, // 5 Wings
    0.664, // 6 Narrow Bend
    0.706, // 7 Shells
    0.751, // 8 Dust Storm
    0.746, // 9 Rush Hour
    1.010, // 10 What Lies Beneath
    1.096, // 11 Two Doors
    0.980, // 12 Field Hospital
    0.870, // 13 White Out
    1.323, // 14 The Gap
    0.794, // 15 Full Bellies
    1.686, // 16 Cold Wind
    0.879, // 17 Ice Breakers
    0.672, // 18 Manta Weather
    1.022, // 19 Thin Ice
    0.396, // 20 Twice Below
    1.163, // 21 Pale Shapes
    1.018, // 22 Wet Feet
    1.334, // 23 Deep Water
    0.813, // 24 Hot Blood
    0.932, // 25 Mosquitoes
    0.701, // 26 The Procession
    0.884, // 27 Haunted Mile
    0.955, // 28 Mud Bath
    1.569, // 29 Nursery
    0.798, // 30 Her Majesty
    1.240, // 31 Bare Rock
    1.284, // 32 Round and Round
    1.294, // 33 Dam Burst
    0.926, // 34 Furnace
    0.907, // 35 Vultures
    0.575, // 36 Crossfire
    0.539, // 37 Aftershock
    1.230, // 38 No Rest
    0.755, // 39 Ash Cloud
    0.631, // 40 King and Queen
    1.587, // 41 Into the Throat
    0.982, // 42 Brood Chamber
    0.988, // 43 Three Hearts
    0.968, // 44 Old Ghosts
    1.027, // 45 Living Walls
    1.135, // 46 Black Sky
    0.824, // 47 Marrow
    0.763, // 48 The Whole Family
    0.787, // 49 Royal Guard
    0.414, // 50 The Titan
];

/// The six towers the scripted player did best with.
#[rustfmt::skip]
pub const ADVISED: [[&str; 6]; 50] = [
    ["pulse", "mortar", "cryo", "", "", ""],
    ["pulse", "mortar", "cryo", "", "", ""],
    ["pulse", "mortar", "cryo", "flamer", "", ""],
    ["pulse", "mortar", "cryo", "flamer", "", ""],
    ["pulse", "mortar", "cryo", "flamer", "flak", ""],
    ["pulse", "mortar", "cryo", "flamer", "flak", ""],
    ["pulse", "mortar", "cryo", "flamer", "flak", "railgun"],
    ["pulse", "mortar", "cryo", "flamer", "flak", "railgun"],
    ["pulse", "mortar", "cryo", "flamer", "flak", "railgun"],
    ["railgun", "cryo", "pulse", "mortar", "flamer", "flak"],
    ["tesla", "cryo", "railgun", "pulse", "mortar", "flamer"],
    ["tesla", "cryo", "railgun", "pulse", "mortar", "flamer"],
    ["tesla", "cryo", "pulse", "mortar", "flamer", "flak"],
    ["railgun", "cryo", "flamer", "rockets", "pulse", "mortar"],
    ["tesla", "cryo", "pulse", "mortar", "flamer", "flak"],
    ["railgun", "cryo", "flak", "pulse", "mortar", "flamer"],
    ["minelayer", "cryo", "pulse", "mortar", "flamer", "flak"],
    ["tesla", "cryo", "pulse", "mortar", "flamer", "flak"],
    ["tesla", "minelayer", "cryo", "rockets", "pulse", "mortar"],
    ["laser", "tesla", "flamer", "cryo", "railgun", "flak"],
    ["minelayer", "railgun", "pulse", "mortar", "cryo", "flamer"],
    ["minelayer", "pulse", "mortar", "cryo", "flamer", "flak"],
    ["minelayer", "railgun", "cryo", "pulse", "mortar", "flamer"],
    ["minelayer", "cryo", "railgun", "pulse", "mortar", "flamer"],
    ["relay", "flak", "rockets", "cryo", "railgun", "minelayer"],
    ["minelayer", "cryo", "relay", "pulse", "mortar", "flamer"],
    ["minelayer", "relay", "railgun", "pulse", "mortar", "cryo"],
    ["railgun", "toxin", "cryo", "relay", "minelayer", "pulse"],
    ["railgun", "cryo", "relay", "toxin", "pulse", "mortar"],
    ["dronepad", "relay", "railgun", "tesla", "cryo", "pulse"],
    ["tesla", "cryo", "relay", "dronepad", "pulse", "mortar"],
    ["railgun", "relay", "rockets", "cryo", "minelayer", "pulse"],
    ["relay", "toxin", "cryo", "rockets", "pulse", "mortar"],
    ["minelayer", "cryo", "relay", "pulse", "mortar", "flamer"],
    ["railgun", "relay", "cryo", "dronepad", "flak", "pulse"],
    ["relay", "dronepad", "minelayer", "toxin", "railgun", "pulse"],
    ["relay", "dronepad", "cryo", "railgun", "tesla", "minelayer"],
    ["relay", "dronepad", "rockets", "minelayer", "pulse", "mortar"],
    ["dronepad", "relay", "flak", "cryo", "pulse", "mortar"],
    ["railgun", "relay", "minelayer", "dronepad", "cryo", "tesla"],
    ["minelayer", "cryo", "rockets", "relay", "railgun", "pulse"],
    ["minelayer", "cryo", "dronepad", "pulse", "relay", "mortar"],
    ["tesla", "relay", "cryo", "railgun", "flak", "pulse"],
    ["relay", "dronepad", "minelayer", "pulse", "mortar", "cryo"],
    ["relay", "minelayer", "cryo", "pulse", "mortar", "flamer"],
    ["relay", "dronepad", "railgun", "rockets", "cryo", "pulse"],
    ["dronepad", "relay", "cryo", "minelayer", "laser", "pulse"],
    ["tesla", "relay", "cryo", "pulse", "railgun", "rockets"],
    ["relay", "dronepad", "cryo", "flak", "pulse", "mortar"],
    ["relay", "dronepad", "rockets", "cryo", "tesla", "pulse"],
];
