//! How strong the creatures of each wave are. Written by `examples/balance.rs`, not by hand.

#[rustfmt::skip]
#[allow(clippy::approx_constant)]
pub const STRENGTHS: [&[f32]; 70] = [
    &[0.298, 0.310, 0.323, 0.336, 0.440, 0.530, 0.623, 0.723, 0.832, 0.950], // 1 First Contact
    &[0.671, 0.698, 0.726, 0.755, 0.959, 1.129, 1.303, 1.486, 1.681, 1.890], // 2 Quick Feet
    &[0.440, 0.458, 0.476, 0.495, 0.611, 0.704, 0.798, 0.896, 0.998, 1.105, 1.219], // 3 Open Ground
    &[0.896, 0.932, 0.969, 1.008, 1.125, 1.212, 1.293, 1.373, 1.453, 1.532, 1.613], // 4 The Swarm
    &[1.138, 1.183, 1.231, 1.280, 1.576, 1.854, 2.138, 2.437, 2.756, 3.097, 3.464], // 5 Wings
    &[0.754, 0.784, 0.816, 0.848, 1.476, 1.778, 2.095, 2.435, 2.805, 3.206, 3.647, 4.129], // 6 Narrow Bend
    &[1.017, 1.058, 1.100, 1.144, 1.840, 2.087, 2.329, 2.576, 2.833, 3.101, 3.380, 3.674], // 7 Shells
    &[0.539, 0.560, 0.582, 0.606, 1.024, 1.234, 1.454, 1.689, 1.945, 2.225, 2.531, 2.865], // 8 Dust Storm
    &[0.909, 0.946, 0.983, 1.023, 1.043, 1.116, 1.185, 1.254, 1.319, 1.387, 1.454, 1.522, 1.591], // 9 Rush Hour
    &[1.181, 1.228, 1.278, 1.329, 1.490, 1.622, 1.748, 1.872, 1.997, 2.122, 2.250, 2.382, 2.517], // 10 What Lies Beneath
    &[1.209, 1.257, 1.307, 1.360, 2.026, 2.154, 2.274, 2.389, 2.504, 2.617, 2.731, 2.845, 2.961], // 11 Two Doors
    &[0.876, 0.911, 0.947, 0.985, 1.691, 1.941, 2.190, 2.447, 2.716, 2.999, 3.298, 3.615, 3.951], // 12 Field Hospital
    &[1.017, 1.058, 1.100, 1.144, 1.561, 1.660, 1.752, 1.841, 1.929, 2.017, 2.105, 2.192, 2.281], // 13 White Out
    &[1.138, 1.183, 1.231, 1.280, 2.096, 2.295, 2.486, 2.674, 2.864, 3.057, 3.256, 3.459, 3.667, 3.883], // 14 The Gap
    &[0.865, 0.899, 0.935, 0.972, 1.481, 1.568, 1.648, 1.726, 1.801, 1.876, 1.952, 2.027, 2.102, 2.179], // 15 Full Bellies
    &[1.462, 1.520, 1.581, 1.644, 2.466, 2.610, 2.744, 2.873, 3.000, 3.125, 3.250, 3.375, 3.501, 3.629], // 16 Cold Wind
    &[1.273, 1.324, 1.377, 1.432, 1.559, 1.771, 1.980, 2.194, 2.416, 2.648, 2.891, 3.146, 3.416, 3.699], // 17 Ice Breakers
    &[0.909, 0.946, 0.983, 1.023, 1.541, 1.713, 1.879, 2.047, 2.219, 2.394, 2.575, 2.764, 2.960, 3.163], // 18 Manta Weather
    &[0.833, 0.866, 0.901, 0.937, 1.297, 1.374, 1.444, 1.511, 1.578, 1.645, 1.710, 1.776, 1.843, 1.909], // 19 Thin Ice
    &[1.372, 1.427, 1.484, 1.543, 1.796, 1.937, 2.070, 2.199, 2.329, 2.459, 2.591, 2.724, 2.860, 2.999], // 20 Twice Below
    &[1.580, 1.643, 1.708, 1.777, 2.767, 2.918, 3.056, 3.189, 3.320, 3.449, 3.577, 3.706, 3.835, 3.965, 4.095], // 21 Pale Shapes
    &[1.017, 1.058, 1.100, 1.144, 1.734, 1.866, 1.989, 2.110, 2.230, 2.350, 2.472, 2.595, 2.720, 2.849, 2.979], // 22 Wet Feet
    &[0.700, 0.728, 0.757, 0.787, 1.435, 1.603, 1.764, 1.928, 2.095, 2.268, 2.447, 2.633, 2.826, 3.029, 3.240], // 23 Deep Water
    &[0.677, 0.704, 0.732, 0.761, 1.845, 1.946, 2.039, 2.127, 2.214, 2.301, 2.386, 2.472, 2.558, 2.644, 2.732], // 24 Hot Blood
    &[0.642, 0.668, 0.694, 0.722, 1.109, 1.169, 1.224, 1.278, 1.330, 1.381, 1.433, 1.485, 1.536, 1.588, 1.641], // 25 Mosquitoes
    &[1.138, 1.183, 1.231, 1.280, 1.915, 2.132, 2.342, 2.553, 2.769, 2.990, 3.220, 3.459, 3.707, 3.965, 4.233], // 26 The Procession
    &[0.876, 0.911, 0.947, 0.985, 1.801, 1.893, 1.977, 2.058, 2.137, 2.214, 2.292, 2.368, 2.445, 2.523, 2.601, 2.679], // 27 Haunted Mile
    &[1.174, 1.221, 1.270, 1.321, 2.531, 2.660, 2.779, 2.892, 3.003, 3.112, 3.221, 3.329, 3.437, 3.546, 3.655, 3.765], // 28 Mud Bath
    &[0.754, 0.784, 0.816, 0.848, 1.088, 1.194, 1.295, 1.395, 1.496, 1.599, 1.704, 1.813, 1.925, 2.039, 2.158, 2.280], // 29 Nursery
    &[1.424, 1.481, 1.540, 1.602, 1.529, 1.727, 1.922, 2.119, 2.323, 2.536, 2.758, 2.991, 3.235, 3.491, 3.762, 4.045], // 30 Her Majesty
    &[1.194, 1.242, 1.291, 1.343, 1.806, 1.897, 1.982, 2.062, 2.142, 2.219, 2.296, 2.374, 2.451, 2.529, 2.607, 2.685], // 31 Bare Rock
    &[1.705, 1.773, 1.844, 1.918, 3.674, 3.861, 4.034, 4.198, 4.359, 4.517, 4.675, 4.831, 4.990, 5.147, 5.306, 5.466], // 32 Round and Round
    &[0.783, 0.814, 0.847, 0.881, 1.384, 1.584, 1.782, 1.986, 2.199, 2.422, 2.658, 2.908, 3.171, 3.451, 3.747, 4.062, 4.395], // 33 Dam Burst
    &[1.056, 1.098, 1.142, 1.188, 1.637, 1.715, 1.787, 1.856, 1.922, 1.989, 2.053, 2.118, 2.184, 2.249, 2.313, 2.379, 2.445], // 34 Furnace
    &[1.478, 1.538, 1.599, 1.663, 2.151, 2.358, 2.556, 2.754, 2.953, 3.155, 3.361, 3.574, 3.792, 4.018, 4.250, 4.492, 4.741], // 35 Vultures
    &[0.306, 0.318, 0.331, 0.344, 0.870, 0.909, 0.944, 0.979, 1.012, 1.045, 1.077, 1.110, 1.142, 1.174, 1.206, 1.239, 1.271, 1.304], // 36 Crossfire
    &[1.593, 1.657, 1.723, 1.792, 1.872, 1.986, 2.090, 2.192, 2.291, 2.390, 2.489, 2.588, 2.688, 2.789, 2.890, 2.994, 3.098, 3.205], // 37 Aftershock
    &[1.213, 1.261, 1.312, 1.364, 2.483, 2.595, 2.697, 2.795, 2.891, 2.984, 3.076, 3.169, 3.260, 3.352, 3.444, 3.536, 3.629, 3.723], // 38 No Rest
    &[0.856, 0.891, 0.926, 0.963, 1.581, 1.653, 1.719, 1.781, 1.841, 1.901, 1.960, 2.018, 2.077, 2.135, 2.193, 2.253, 2.312, 2.371], // 39 Ash Cloud
    &[0.881, 0.917, 0.953, 0.992, 1.941, 2.029, 2.109, 2.186, 2.261, 2.333, 2.406, 2.477, 2.550, 2.621, 2.693, 2.765, 2.838, 2.910], // 40 King and Queen
    &[1.611, 1.675, 1.742, 1.812, 3.861, 4.028, 4.179, 4.322, 4.461, 4.599, 4.734, 4.868, 5.002, 5.135, 5.269, 5.403, 5.538, 5.672, 5.809], // 41 Into the Throat
    &[1.028, 1.069, 1.112, 1.156, 1.657, 1.728, 1.794, 1.855, 1.915, 1.973, 2.032, 2.090, 2.147, 2.204, 2.261, 2.319, 2.377, 2.434, 2.493], // 42 Brood Chamber
    &[1.240, 1.289, 1.341, 1.394, 2.368, 2.469, 2.562, 2.650, 2.736, 2.820, 2.902, 2.984, 3.067, 3.149, 3.230, 3.312, 3.395, 3.478, 3.561], // 43 Three Hearts
    &[1.280, 1.331, 1.385, 1.440, 2.240, 2.332, 2.415, 2.493, 2.571, 2.645, 2.719, 2.793, 2.866, 2.939, 3.012, 3.084, 3.158, 3.231, 3.304, 3.379], // 44 Old Ghosts
    &[0.823, 0.856, 0.890, 0.925, 1.678, 1.747, 1.810, 1.869, 1.926, 1.983, 2.039, 2.094, 2.148, 2.203, 2.258, 2.312, 2.367, 2.422, 2.477, 2.533], // 45 Living Walls
    &[1.026, 1.067, 1.109, 1.154, 1.996, 2.077, 2.152, 2.223, 2.290, 2.358, 2.424, 2.489, 2.554, 2.619, 2.684, 2.749, 2.814, 2.879, 2.946, 3.011], // 46 Black Sky
    &[1.540, 1.602, 1.666, 1.733, 2.700, 2.809, 2.910, 3.006, 3.098, 3.188, 3.278, 3.366, 3.454, 3.542, 3.630, 3.717, 3.805, 3.894, 3.983, 4.072], // 47 Marrow
    &[1.197, 1.245, 1.295, 1.347, 1.715, 1.785, 1.849, 1.909, 1.968, 2.026, 2.082, 2.139, 2.195, 2.250, 2.306, 2.362, 2.418, 2.474, 2.531, 2.588], // 48 The Whole Family
    &[0.383, 0.398, 0.414, 0.430, 0.647, 0.673, 0.697, 0.718, 0.740, 0.760, 0.781, 0.800, 0.820, 0.840, 0.860, 0.880, 0.900, 0.921, 0.940, 0.961, 0.981], // 49 Royal Guard
    &[1.138, 1.183, 1.231, 1.280, 1.754, 1.857, 1.952, 2.043, 2.134, 2.222, 2.311, 2.401, 2.490, 2.581, 2.672, 2.765, 2.858, 2.953, 3.049, 3.148, 3.247], // 50 The Titan
    &[1.073, 1.116, 1.161, 1.207, 2.689, 2.794, 2.889, 2.979, 3.067, 3.153, 3.237, 3.320, 3.403, 3.486, 3.568, 3.651, 3.734, 3.816, 3.900, 3.983, 4.067], // 51 White Sand
    &[2.070, 2.153, 2.239, 2.329, 3.425, 3.560, 3.683, 3.801, 3.914, 4.025, 4.134, 4.241, 4.350, 4.456, 4.564, 4.671, 4.779, 4.886, 4.995, 5.103, 5.213, 5.323], // 52 Splinters
    &[1.507, 1.568, 1.630, 1.695, 2.331, 2.417, 2.497, 2.572, 2.644, 2.714, 2.783, 2.853, 2.921, 2.988, 3.057, 3.124, 3.191, 3.260, 3.328, 3.396, 3.465, 3.534], // 53 Cracked Open
    &[1.964, 2.043, 2.124, 2.209, 3.326, 3.450, 3.563, 3.669, 3.773, 3.873, 3.973, 4.071, 4.168, 4.265, 4.362, 4.458, 4.555, 4.652, 4.749, 4.846, 4.945, 5.043], // 54 Crown of Glass
    &[0.936, 0.974, 1.013, 1.053, 2.111, 2.187, 2.256, 2.320, 2.383, 2.444, 2.504, 2.563, 2.622, 2.681, 2.739, 2.797, 2.856, 2.914, 2.972, 3.031, 3.090, 3.149, 3.208], // 55 Power Cut
    &[1.497, 1.557, 1.620, 1.684, 2.790, 2.890, 2.981, 3.067, 3.149, 3.230, 3.309, 3.387, 3.465, 3.542, 3.620, 3.696, 3.774, 3.850, 3.928, 4.005, 4.082, 4.161, 4.239], // 56 Both Banks
    &[1.397, 1.453, 1.511, 1.571, 2.486, 2.576, 2.656, 2.733, 2.807, 2.878, 2.950, 3.019, 3.088, 3.158, 3.226, 3.295, 3.363, 3.432, 3.500, 3.570, 3.639, 3.709, 3.778], // 57 Hourglass
    &[0.992, 1.032, 1.073, 1.116, 2.170, 2.245, 2.312, 2.376, 2.438, 2.499, 2.557, 2.616, 2.673, 2.731, 2.788, 2.845, 2.902, 2.959, 3.016, 3.073, 3.130, 3.187, 3.246, 3.303], // 58 Choir
    &[0.619, 0.644, 0.670, 0.697, 1.222, 1.264, 1.302, 1.338, 1.373, 1.406, 1.440, 1.473, 1.505, 1.538, 1.570, 1.602, 1.634, 1.665, 1.698, 1.731, 1.762, 1.795, 1.828, 1.860], // 59 Dead Calm
    &[1.187, 1.234, 1.284, 1.335, 2.596, 2.685, 2.765, 2.842, 2.916, 2.988, 3.059, 3.128, 3.197, 3.266, 3.335, 3.402, 3.470, 3.539, 3.607, 3.675, 3.744, 3.813, 3.882, 3.951], // 60 The Hollowed
    &[1.090, 1.134, 1.179, 1.227, 3.003, 3.102, 3.192, 3.278, 3.360, 3.439, 3.518, 3.595, 3.671, 3.748, 3.823, 3.898, 3.974, 4.048, 4.123, 4.199, 4.274, 4.351, 4.427, 4.503, 4.580], // 61 Going Down
    &[1.442, 1.499, 1.559, 1.622, 2.491, 2.574, 2.649, 2.719, 2.787, 2.853, 2.918, 2.982, 3.045, 3.109, 3.171, 3.234, 3.296, 3.358, 3.421, 3.484, 3.546, 3.609, 3.672, 3.735, 3.799], // 62 Four Doors
    &[1.087, 1.130, 1.175, 1.222, 2.492, 2.572, 2.645, 2.712, 2.778, 2.842, 2.904, 2.965, 3.026, 3.087, 3.147, 3.207, 3.266, 3.326, 3.386, 3.445, 3.505, 3.566, 3.626, 3.686, 3.747, 3.807], // 63 Dry Veins
    &[0.844, 0.877, 0.912, 0.949, 1.489, 1.537, 1.580, 1.621, 1.660, 1.698, 1.736, 1.772, 1.809, 1.844, 1.880, 1.916, 1.952, 1.988, 2.023, 2.059, 2.094, 2.131, 2.167, 2.203, 2.239, 2.275], // 64 Back to Back
    &[1.168, 1.214, 1.263, 1.314, 2.220, 2.291, 2.356, 2.416, 2.474, 2.532, 2.587, 2.641, 2.695, 2.750, 2.803, 2.856, 2.909, 2.963, 3.016, 3.069, 3.122, 3.176, 3.230, 3.283, 3.338, 3.392], // 65 Their Own Dead
    &[0.674, 0.701, 0.729, 0.758, 1.204, 1.251, 1.294, 1.335, 1.376, 1.415, 1.453, 1.491, 1.529, 1.566, 1.604, 1.641, 1.680, 1.718, 1.756, 1.794, 1.832, 1.871, 1.910, 1.949, 1.989, 2.029, 2.069], // 66 Thirst
    &[1.115, 1.159, 1.206, 1.254, 2.497, 2.575, 2.644, 2.710, 2.773, 2.835, 2.895, 2.955, 3.013, 3.071, 3.128, 3.186, 3.244, 3.301, 3.358, 3.416, 3.473, 3.531, 3.588, 3.646, 3.704, 3.762, 3.821], // 67 Landslide
    &[1.051, 1.093, 1.137, 1.183, 1.715, 1.768, 1.816, 1.861, 1.905, 1.947, 1.988, 2.029, 2.069, 2.109, 2.149, 2.189, 2.228, 2.267, 2.306, 2.346, 2.385, 2.425, 2.464, 2.504, 2.543, 2.583, 2.624], // 68 Two Coats
    &[0.559, 0.581, 0.605, 0.629, 0.884, 0.932, 0.974, 1.016, 1.057, 1.096, 1.137, 1.176, 1.217, 1.256, 1.297, 1.338, 1.379, 1.421, 1.463, 1.506, 1.548, 1.592, 1.638, 1.683, 1.728, 1.774, 1.821, 1.869], // 69 Before the Door
    &[0.728, 0.757, 0.787, 0.819, 1.190, 1.226, 1.259, 1.289, 1.318, 1.346, 1.374, 1.401, 1.428, 1.455, 1.481, 1.508, 1.534, 1.560, 1.586, 1.613, 1.638, 1.665, 1.691, 1.718, 1.744, 1.771, 1.797, 1.824], // 70 The Hollow
];

/// How many towers may stand for the third star.
#[rustfmt::skip]
pub const FEW: [usize; 70] = [
    4, 4, 7, 4, 7, 5, 5, 8, 6, 12, 6, 6, 8, 8, 5, 8, 5, 8, 6, 8, 5, 8, 5, 6, 8, 5, 5, 8, 6, 8, 8, 6, 8, 8, 6, 8, 8, 5, 8, 8, 8, 8, 8, 5, 5, 9, 5, 8, 5, 8, 10, 10, 5, 15, 8, 7, 9, 8, 8, 8, 9, 8, 7, 16, 9, 12, 12, 12, 10, 8,
];

/// How strong alphas and bosses are, on top of their waves.
#[rustfmt::skip]
pub const BOSSES: [f32; 70] = [
    0.80, 0.56, 0.45, 0.99, 0.45, 0.48, 0.45, 0.46, 0.40, 0.59, 0.50, 0.45, 0.45, 0.50, 0.72, 1.10, 0.45, 1.10, 0.45, 0.43, 0.30, 1.07, 0.45, 0.48, 0.45, 0.72, 0.45, 0.45, 0.45, 0.45, 1.10, 0.58, 0.31, 0.45, 0.45, 1.10, 0.37, 1.10, 1.10, 0.50, 0.30, 1.10, 1.10, 0.45, 0.48, 0.62, 0.58, 0.53, 1.10, 0.30, 0.43, 0.45, 0.45, 0.30, 0.45, 0.30, 0.45, 1.10, 0.45, 0.70, 0.45, 0.45, 1.02, 0.45, 0.30, 0.99, 0.82, 0.78, 0.45, 0.53,
];

/// Six towers that win the level; from the sixth on they hardly do so without a loss.
#[rustfmt::skip]
pub const ADVISED: [[&str; 6]; 70] = [
    ["pulse", "mortar", "", "", "", ""],
    ["pulse", "mortar", "flamer", "", "", ""],
    ["pulse", "mortar", "flamer", "rockets", "", ""],
    ["pulse", "mortar", "flamer", "rockets", "", ""],
    ["pulse", "mortar", "flamer", "rockets", "flak", ""],
    ["pulse", "mortar", "flamer", "rockets", "flak", ""],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "rockets", "flak", "railgun", "cryo"],
    ["pulse", "mortar", "flamer", "rockets", "railgun", "cryo"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "cryo"],
    ["mortar", "flamer", "rockets", "flak", "railgun", "cryo"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "flak", "cryo", "tesla"],
    ["pulse", "rockets", "flak", "railgun", "cryo", "minelayer"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["mortar", "flamer", "rockets", "flak", "railgun", "cryo"],
    ["pulse", "mortar", "flamer", "rockets", "cryo", "laser"],
    ["mortar", "railgun", "cryo", "tesla", "minelayer", "laser"],
    ["pulse", "mortar", "rockets", "cryo", "minelayer", "laser"],
    ["pulse", "mortar", "rockets", "railgun", "tesla", "relay"],
    ["pulse", "flak", "railgun", "cryo", "laser", "relay"],
    ["pulse", "rockets", "flak", "tesla", "laser", "relay"],
    ["pulse", "mortar", "rockets", "flak", "minelayer", "toxin"],
    ["pulse", "flamer", "flak", "railgun", "cryo", "toxin"],
    ["pulse", "flamer", "rockets", "flak", "railgun", "toxin"],
    ["pulse", "rockets", "cryo", "tesla", "minelayer", "laser"],
    ["mortar", "cryo", "minelayer", "laser", "relay", "toxin"],
    ["mortar", "flak", "cryo", "laser", "relay", "dronepad"],
    ["mortar", "rockets", "flak", "cryo", "tesla", "toxin"],
    ["pulse", "flamer", "flak", "cryo", "tesla", "dronepad"],
    ["mortar", "flamer", "railgun", "cryo", "tesla", "relay"],
    ["mortar", "railgun", "tesla", "minelayer", "laser", "relay"],
    ["mortar", "flamer", "flak", "laser", "relay", "toxin"],
    ["flamer", "rockets", "railgun", "cryo", "laser", "relay"],
    ["mortar", "rockets", "laser", "relay", "toxin", "dronepad"],
    ["pulse", "mortar", "flamer", "laser", "relay", "toxin"],
    ["pulse", "mortar", "railgun", "tesla", "minelayer", "dronepad"],
    ["pulse", "flamer", "cryo", "tesla", "minelayer", "laser"],
    ["flamer", "rockets", "railgun", "cryo", "tesla", "toxin"],
    ["flamer", "rockets", "flak", "tesla", "minelayer", "relay"],
    ["mortar", "flamer", "railgun", "cryo", "minelayer", "relay"],
    ["pulse", "rockets", "cryo", "minelayer", "laser", "toxin"],
    ["pulse", "flamer", "rockets", "flak", "cryo", "relay"],
    ["pulse", "mortar", "flak", "cryo", "minelayer", "toxin"],
    ["flamer", "rockets", "cryo", "tesla", "minelayer", "relay"],
    ["pulse", "mortar", "cryo", "relay", "toxin", "dronepad"],
    ["rockets", "flak", "tesla", "laser", "relay", "toxin"],
    ["mortar", "flak", "railgun", "cryo", "laser", "toxin"],
    ["pulse", "mortar", "rockets", "railgun", "cryo", "minelayer"],
    ["rockets", "flak", "tesla", "minelayer", "laser", "relay"],
    ["mortar", "flamer", "cryo", "laser", "relay", "toxin"],
    ["flamer", "rockets", "cryo", "minelayer", "laser", "dronepad"],
    ["pulse", "rockets", "minelayer", "relay", "toxin", "dronepad"],
    ["flamer", "rockets", "railgun", "minelayer", "laser", "relay"],
    ["pulse", "mortar", "rockets", "cryo", "relay", "toxin"],
    ["pulse", "mortar", "flamer", "railgun", "minelayer", "relay"],
    ["pulse", "railgun", "cryo", "minelayer", "laser", "dronepad"],
    ["pulse", "flamer", "tesla", "minelayer", "relay", "toxin"],
    ["mortar", "rockets", "flak", "tesla", "minelayer", "relay"],
    ["mortar", "flamer", "flak", "railgun", "minelayer", "laser"],
    ["pulse", "flamer", "flak", "cryo", "tesla", "laser"],
    ["pulse", "mortar", "flak", "cryo", "minelayer", "relay"],
    ["flamer", "rockets", "flak", "railgun", "cryo", "relay"],
    ["mortar", "flamer", "railgun", "cryo", "tesla", "toxin"],
    ["mortar", "flamer", "railgun", "tesla", "relay", "toxin"],
    ["mortar", "rockets", "flak", "tesla", "minelayer", "laser"],
    ["mortar", "flamer", "rockets", "flak", "cryo", "toxin"],
    ["flamer", "rockets", "cryo", "tesla", "minelayer", "relay"],
];

/// The six with which the scripted player loses nothing.
#[rustfmt::skip]
pub const BEST: [[&str; 6]; 70] = [
    ["pulse", "mortar", "", "", "", ""],
    ["pulse", "mortar", "flamer", "", "", ""],
    ["pulse", "mortar", "flamer", "rockets", "", ""],
    ["pulse", "mortar", "flamer", "rockets", "", ""],
    ["pulse", "mortar", "flamer", "rockets", "flak", ""],
    ["pulse", "mortar", "flamer", "rockets", "flak", ""],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["mortar", "flamer", "rockets", "flak", "railgun", "cryo"],
    ["mortar", "flamer", "rockets", "flak", "railgun", "cryo"],
    ["pulse", "flamer", "rockets", "flak", "railgun", "cryo"],
    ["pulse", "mortar", "rockets", "flak", "cryo", "tesla"],
    ["pulse", "flamer", "rockets", "flak", "cryo", "tesla"],
    ["pulse", "mortar", "rockets", "flak", "cryo", "tesla"],
    ["pulse", "mortar", "flamer", "flak", "cryo", "minelayer"],
    ["rockets", "flak", "railgun", "cryo", "tesla", "minelayer"],
    ["pulse", "mortar", "flamer", "rockets", "railgun", "cryo"],
    ["mortar", "flamer", "rockets", "railgun", "cryo", "laser"],
    ["mortar", "flamer", "flak", "railgun", "minelayer", "laser"],
    ["pulse", "flamer", "flak", "cryo", "tesla", "laser"],
    ["pulse", "flamer", "rockets", "railgun", "cryo", "laser"],
    ["pulse", "mortar", "rockets", "flak", "laser", "relay"],
    ["pulse", "rockets", "cryo", "minelayer", "laser", "relay"],
    ["pulse", "rockets", "flak", "tesla", "relay", "toxin"],
    ["pulse", "rockets", "cryo", "tesla", "laser", "relay"],
    ["pulse", "mortar", "flamer", "flak", "tesla", "relay"],
    ["pulse", "mortar", "rockets", "flak", "cryo", "relay"],
    ["mortar", "cryo", "minelayer", "laser", "relay", "toxin"],
    ["pulse", "mortar", "flamer", "railgun", "relay", "dronepad"],
    ["pulse", "rockets", "railgun", "cryo", "relay", "dronepad"],
    ["rockets", "flak", "cryo", "minelayer", "laser", "toxin"],
    ["rockets", "cryo", "minelayer", "laser", "relay", "dronepad"],
    ["mortar", "flak", "railgun", "cryo", "tesla", "minelayer"],
    ["pulse", "railgun", "cryo", "tesla", "relay", "dronepad"],
    ["pulse", "mortar", "cryo", "minelayer", "relay", "toxin"],
    ["pulse", "rockets", "laser", "relay", "toxin", "dronepad"],
    ["rockets", "flak", "railgun", "cryo", "relay", "dronepad"],
    ["pulse", "cryo", "tesla", "minelayer", "relay", "dronepad"],
    ["pulse", "mortar", "rockets", "railgun", "laser", "relay"],
    ["railgun", "cryo", "tesla", "minelayer", "laser", "toxin"],
    ["flamer", "rockets", "flak", "railgun", "cryo", "minelayer"],
    ["mortar", "flamer", "cryo", "tesla", "laser", "relay"],
    ["pulse", "flamer", "rockets", "tesla", "laser", "relay"],
    ["pulse", "mortar", "rockets", "railgun", "cryo", "minelayer"],
    ["pulse", "rockets", "railgun", "cryo", "minelayer", "relay"],
    ["pulse", "rockets", "flak", "tesla", "relay", "toxin"],
    ["pulse", "rockets", "flak", "railgun", "relay", "toxin"],
    ["pulse", "mortar", "rockets", "laser", "relay", "toxin"],
    ["pulse", "flamer", "rockets", "railgun", "laser", "relay"],
    ["rockets", "railgun", "cryo", "minelayer", "laser", "dronepad"],
    ["pulse", "flak", "railgun", "cryo", "minelayer", "laser"],
    ["mortar", "rockets", "flak", "cryo", "tesla", "relay"],
    ["rockets", "flak", "railgun", "cryo", "minelayer", "laser"],
    ["rockets", "flak", "railgun", "tesla", "minelayer", "relay"],
    ["pulse", "flamer", "cryo", "tesla", "minelayer", "laser"],
    ["pulse", "mortar", "flamer", "rockets", "laser", "relay"],
    ["pulse", "railgun", "cryo", "minelayer", "relay", "dronepad"],
    ["pulse", "railgun", "cryo", "tesla", "minelayer", "relay"],
    ["mortar", "flamer", "rockets", "cryo", "laser", "toxin"],
    ["pulse", "mortar", "railgun", "cryo", "laser", "relay"],
    ["mortar", "flamer", "rockets", "flak", "cryo", "tesla"],
    ["flamer", "rockets", "flak", "cryo", "relay", "toxin"],
    ["rockets", "railgun", "cryo", "tesla", "laser", "relay"],
    ["flamer", "rockets", "flak", "railgun", "cryo", "relay"],
    ["pulse", "minelayer", "relay", "railgun", "cryo", "mortar"],
    ["pulse", "flamer", "railgun", "cryo", "laser", "relay"],
    ["pulse", "flamer", "railgun", "cryo", "laser", "relay"],
    ["pulse", "rockets", "railgun", "cryo", "laser", "relay"],
    ["rockets", "flak", "railgun", "cryo", "minelayer", "laser"],
];
