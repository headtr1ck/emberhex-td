//! How strong the creatures of each wave are. Written by `examples/balance.rs`, not by hand.

#[rustfmt::skip]
#[allow(clippy::approx_constant)]
pub const STRENGTHS: [&[f32]; 70] = [
    &[0.298, 0.310, 0.323, 0.336, 0.440, 0.530, 0.623, 0.723, 0.832, 0.950], // 1 First Contact
    &[0.671, 0.698, 0.726, 0.755, 0.959, 1.129, 1.303, 1.486, 1.681, 1.890], // 2 Quick Feet
    &[0.440, 0.458, 0.476, 0.495, 0.611, 0.704, 0.798, 0.896, 0.998, 1.105, 1.219], // 3 Open Ground
    &[0.896, 0.932, 0.969, 1.008, 1.125, 1.212, 1.293, 1.373, 1.453, 1.532, 1.613], // 4 The Swarm
    &[1.138, 1.183, 1.231, 1.280, 1.576, 1.854, 2.138, 2.437, 2.756, 3.097, 3.464], // 5 Wings
    &[0.754, 0.784, 0.816, 0.848, 1.399, 1.686, 1.986, 2.309, 2.659, 3.040, 3.458, 3.915], // 6 Narrow Bend
    &[1.017, 1.058, 1.100, 1.144, 1.591, 1.804, 2.013, 2.227, 2.449, 2.680, 2.922, 3.176], // 7 Shells
    &[0.539, 0.560, 0.582, 0.606, 0.943, 1.137, 1.339, 1.556, 1.792, 2.050, 2.331, 2.639], // 8 Dust Storm
    &[0.909, 0.946, 0.983, 1.023, 0.606, 0.649, 0.689, 0.729, 0.767, 0.806, 0.845, 0.885, 0.925], // 9 Rush Hour
    &[1.181, 1.228, 1.278, 1.329, 1.500, 1.633, 1.759, 1.884, 2.010, 2.136, 2.265, 2.397, 2.533], // 10 What Lies Beneath
    &[1.209, 1.257, 1.307, 1.360, 1.922, 2.044, 2.158, 2.267, 2.376, 2.483, 2.591, 2.699, 2.809], // 11 Two Doors
    &[0.876, 0.911, 0.947, 0.985, 1.513, 1.737, 1.960, 2.190, 2.431, 2.684, 2.952, 3.235, 3.536], // 12 Field Hospital
    &[1.017, 1.058, 1.100, 1.144, 1.439, 1.530, 1.615, 1.697, 1.778, 1.859, 1.940, 2.021, 2.103], // 13 White Out
    &[1.138, 1.183, 1.231, 1.280, 1.782, 1.952, 2.114, 2.274, 2.436, 2.600, 2.768, 2.941, 3.118, 3.301], // 14 The Gap
    &[0.865, 0.899, 0.935, 0.972, 1.446, 1.531, 1.609, 1.685, 1.759, 1.832, 1.906, 1.979, 2.053, 2.128], // 15 Full Bellies
    &[1.462, 1.520, 1.581, 1.644, 2.445, 2.588, 2.720, 2.848, 2.974, 3.098, 3.222, 3.346, 3.471, 3.598], // 16 Cold Wind
    &[1.273, 1.324, 1.377, 1.432, 1.479, 1.680, 1.879, 2.082, 2.292, 2.512, 2.743, 2.985, 3.241, 3.510], // 17 Ice Breakers
    &[0.909, 0.946, 0.983, 1.023, 1.538, 1.710, 1.876, 2.044, 2.215, 2.390, 2.571, 2.759, 2.955, 3.158], // 18 Manta Weather
    &[0.833, 0.866, 0.901, 0.937, 1.237, 1.310, 1.377, 1.441, 1.505, 1.568, 1.631, 1.694, 1.757, 1.821], // 19 Thin Ice
    &[1.372, 1.427, 1.484, 1.543, 1.845, 1.990, 2.127, 2.260, 2.393, 2.527, 2.662, 2.799, 2.939, 3.081], // 20 Twice Below
    &[1.580, 1.643, 1.708, 1.777, 2.965, 3.127, 3.275, 3.418, 3.558, 3.696, 3.834, 3.972, 4.110, 4.249, 4.389], // 21 Pale Shapes
    &[1.017, 1.058, 1.100, 1.144, 1.645, 1.770, 1.887, 2.002, 2.116, 2.230, 2.345, 2.462, 2.581, 2.703, 2.826], // 22 Wet Feet
    &[0.700, 0.728, 0.757, 0.787, 1.401, 1.565, 1.723, 1.883, 2.046, 2.215, 2.390, 2.571, 2.760, 2.958, 3.164], // 23 Deep Water
    &[0.677, 0.704, 0.732, 0.761, 1.733, 1.828, 1.915, 1.998, 2.080, 2.161, 2.241, 2.322, 2.403, 2.484, 2.566], // 24 Hot Blood
    &[0.642, 0.668, 0.694, 0.722, 1.008, 1.063, 1.113, 1.162, 1.209, 1.256, 1.303, 1.350, 1.397, 1.444, 1.492], // 25 Mosquitoes
    &[1.138, 1.183, 1.231, 1.280, 1.842, 2.051, 2.253, 2.456, 2.664, 2.877, 3.098, 3.327, 3.566, 3.814, 4.072], // 26 The Procession
    &[0.876, 0.911, 0.947, 0.985, 1.927, 2.025, 2.115, 2.202, 2.286, 2.369, 2.452, 2.534, 2.616, 2.699, 2.783, 2.866], // 27 Haunted Mile
    &[1.174, 1.221, 1.270, 1.321, 2.447, 2.572, 2.687, 2.796, 2.903, 3.009, 3.114, 3.218, 3.323, 3.428, 3.534, 3.640], // 28 Mud Bath
    &[0.754, 0.784, 0.816, 0.848, 1.083, 1.188, 1.289, 1.388, 1.489, 1.591, 1.696, 1.804, 1.915, 2.029, 2.147, 2.269], // 29 Nursery
    &[1.424, 1.481, 1.540, 1.602, 1.521, 1.718, 1.912, 2.109, 2.312, 2.523, 2.744, 2.976, 3.219, 3.474, 3.743, 4.025], // 30 Her Majesty
    &[1.194, 1.242, 1.291, 1.343, 1.774, 1.864, 1.947, 2.026, 2.104, 2.180, 2.256, 2.332, 2.408, 2.484, 2.561, 2.638], // 31 Bare Rock
    &[1.705, 1.773, 1.844, 1.918, 3.552, 3.733, 3.900, 4.059, 4.214, 4.367, 4.520, 4.671, 4.824, 4.976, 5.130, 5.284], // 32 Round and Round
    &[0.783, 0.814, 0.847, 0.881, 1.338, 1.531, 1.723, 1.920, 2.126, 2.342, 2.570, 2.811, 3.066, 3.336, 3.623, 3.927, 4.249], // 33 Dam Burst
    &[1.056, 1.098, 1.142, 1.188, 1.605, 1.682, 1.752, 1.819, 1.885, 1.949, 2.013, 2.077, 2.140, 2.204, 2.268, 2.332, 2.397], // 34 Furnace
    &[1.478, 1.538, 1.599, 1.663, 2.203, 2.415, 2.618, 2.820, 3.024, 3.231, 3.442, 3.660, 3.884, 4.115, 4.353, 4.600, 4.855], // 35 Vultures
    &[0.306, 0.318, 0.331, 0.344, 0.871, 0.910, 0.946, 0.981, 1.014, 1.047, 1.079, 1.112, 1.144, 1.176, 1.208, 1.241, 1.273, 1.306], // 36 Crossfire
    &[1.593, 1.657, 1.723, 1.792, 1.863, 1.976, 2.080, 2.181, 2.280, 2.378, 2.477, 2.575, 2.675, 2.775, 2.876, 2.979, 3.083, 3.189], // 37 Aftershock
    &[1.213, 1.261, 1.312, 1.364, 2.581, 2.698, 2.804, 2.906, 3.005, 3.102, 3.198, 3.294, 3.389, 3.485, 3.580, 3.676, 3.773, 3.870], // 38 No Rest
    &[0.856, 0.891, 0.926, 0.963, 1.536, 1.606, 1.670, 1.730, 1.789, 1.847, 1.904, 1.961, 2.018, 2.074, 2.131, 2.189, 2.246, 2.304], // 39 Ash Cloud
    &[0.881, 0.917, 0.953, 0.992, 1.883, 1.968, 2.046, 2.120, 2.193, 2.263, 2.334, 2.403, 2.473, 2.542, 2.612, 2.682, 2.753, 2.823], // 40 King and Queen
    &[1.611, 1.675, 1.742, 1.812, 3.881, 4.048, 4.200, 4.344, 4.484, 4.622, 4.758, 4.893, 5.027, 5.161, 5.296, 5.430, 5.566, 5.701, 5.838], // 41 Into the Throat
    &[1.028, 1.069, 1.112, 1.156, 1.697, 1.770, 1.837, 1.900, 1.961, 2.021, 2.081, 2.140, 2.199, 2.257, 2.316, 2.375, 2.434, 2.493, 2.553], // 42 Brood Chamber
    &[1.240, 1.289, 1.341, 1.394, 2.504, 2.611, 2.709, 2.803, 2.893, 2.982, 3.069, 3.156, 3.243, 3.330, 3.416, 3.503, 3.590, 3.678, 3.766], // 43 Three Hearts
    &[1.280, 1.331, 1.385, 1.440, 2.229, 2.320, 2.403, 2.481, 2.558, 2.632, 2.706, 2.779, 2.852, 2.924, 2.997, 3.069, 3.142, 3.215, 3.288, 3.362], // 44 Old Ghosts
    &[0.823, 0.856, 0.890, 0.925, 1.463, 1.523, 1.578, 1.629, 1.679, 1.728, 1.777, 1.825, 1.872, 1.920, 1.968, 2.015, 2.063, 2.111, 2.159, 2.208], // 45 Living Walls
    &[1.026, 1.067, 1.109, 1.154, 1.770, 1.842, 1.908, 1.971, 2.031, 2.091, 2.149, 2.207, 2.265, 2.322, 2.380, 2.438, 2.495, 2.553, 2.612, 2.670], // 46 Black Sky
    &[1.540, 1.602, 1.666, 1.733, 2.610, 2.716, 2.813, 2.906, 2.995, 3.082, 3.169, 3.254, 3.339, 3.424, 3.509, 3.594, 3.679, 3.765, 3.851, 3.937], // 47 Marrow
    &[1.197, 1.245, 1.295, 1.347, 1.707, 1.776, 1.840, 1.900, 1.958, 2.016, 2.072, 2.128, 2.184, 2.239, 2.295, 2.350, 2.406, 2.462, 2.518, 2.575], // 48 The Whole Family
    &[0.383, 0.398, 0.414, 0.430, 0.664, 0.690, 0.714, 0.736, 0.758, 0.779, 0.800, 0.820, 0.841, 0.861, 0.882, 0.902, 0.922, 0.943, 0.963, 0.984, 1.005], // 49 Royal Guard
    &[1.138, 1.183, 1.231, 1.280, 1.745, 1.848, 1.942, 2.033, 2.123, 2.211, 2.300, 2.389, 2.478, 2.568, 2.659, 2.751, 2.844, 2.938, 3.034, 3.132, 3.231], // 50 The Titan
    &[1.073, 1.116, 1.161, 1.207, 2.754, 2.861, 2.959, 3.051, 3.141, 3.229, 3.315, 3.400, 3.485, 3.570, 3.654, 3.739, 3.824, 3.908, 3.994, 4.079, 4.165], // 51 White Sand
    &[2.070, 2.153, 2.239, 2.329, 3.442, 3.578, 3.702, 3.820, 3.934, 4.045, 4.155, 4.263, 4.372, 4.479, 4.587, 4.695, 4.803, 4.911, 5.020, 5.129, 5.239, 5.350], // 52 Splinters
    &[1.507, 1.568, 1.630, 1.695, 2.457, 2.548, 2.632, 2.711, 2.787, 2.861, 2.934, 3.007, 3.079, 3.150, 3.222, 3.293, 3.364, 3.436, 3.508, 3.580, 3.652, 3.725], // 53 Cracked Open
    &[1.964, 2.043, 2.124, 2.209, 3.406, 3.533, 3.649, 3.758, 3.864, 3.967, 4.069, 4.169, 4.269, 4.368, 4.467, 4.566, 4.665, 4.764, 4.864, 4.963, 5.064, 5.165], // 54 Crown of Glass
    &[0.936, 0.974, 1.013, 1.053, 2.041, 2.114, 2.181, 2.243, 2.304, 2.363, 2.421, 2.478, 2.535, 2.592, 2.648, 2.704, 2.761, 2.817, 2.873, 2.930, 2.987, 3.044, 3.101], // 55 Power Cut
    &[1.497, 1.557, 1.620, 1.684, 3.027, 3.135, 3.234, 3.327, 3.416, 3.504, 3.590, 3.675, 3.759, 3.843, 3.927, 4.010, 4.094, 4.177, 4.261, 4.345, 4.429, 4.514, 4.599], // 56 Both Banks
    &[1.397, 1.453, 1.511, 1.571, 2.227, 2.307, 2.379, 2.448, 2.514, 2.578, 2.642, 2.704, 2.766, 2.828, 2.889, 2.951, 3.012, 3.074, 3.135, 3.197, 3.259, 3.322, 3.384], // 57 Hourglass
    &[0.992, 1.032, 1.073, 1.116, 2.038, 2.109, 2.172, 2.232, 2.290, 2.347, 2.402, 2.457, 2.511, 2.565, 2.619, 2.672, 2.726, 2.779, 2.833, 2.887, 2.940, 2.994, 3.049, 3.103], // 58 Choir
    &[0.619, 0.644, 0.670, 0.697, 1.123, 1.161, 1.196, 1.229, 1.261, 1.292, 1.323, 1.353, 1.383, 1.413, 1.442, 1.472, 1.501, 1.530, 1.560, 1.590, 1.619, 1.649, 1.679, 1.709], // 59 Dead Calm
    &[1.187, 1.234, 1.284, 1.335, 2.736, 2.830, 2.915, 2.996, 3.074, 3.150, 3.224, 3.297, 3.370, 3.443, 3.515, 3.586, 3.658, 3.730, 3.802, 3.874, 3.946, 4.019, 4.092, 4.165], // 60 The Hollowed
    &[1.090, 1.134, 1.179, 1.227, 3.028, 3.128, 3.219, 3.305, 3.388, 3.468, 3.547, 3.625, 3.702, 3.779, 3.855, 3.931, 4.007, 4.082, 4.158, 4.234, 4.310, 4.387, 4.464, 4.541, 4.618], // 61 Going Down
    &[1.442, 1.499, 1.559, 1.622, 2.626, 2.713, 2.792, 2.866, 2.938, 3.007, 3.076, 3.143, 3.210, 3.277, 3.343, 3.409, 3.474, 3.540, 3.606, 3.672, 3.738, 3.804, 3.871, 3.937, 4.004], // 62 Four Doors
    &[1.087, 1.130, 1.175, 1.222, 2.086, 2.153, 2.214, 2.270, 2.325, 2.379, 2.431, 2.482, 2.533, 2.584, 2.634, 2.684, 2.734, 2.784, 2.834, 2.884, 2.934, 2.985, 3.035, 3.085, 3.136, 3.187], // 63 Dry Veins
    &[0.844, 0.877, 0.912, 0.949, 1.482, 1.529, 1.572, 1.613, 1.652, 1.690, 1.727, 1.763, 1.800, 1.835, 1.871, 1.907, 1.942, 1.978, 2.013, 2.049, 2.084, 2.120, 2.156, 2.192, 2.228, 2.264], // 64 Back to Back
    &[1.168, 1.214, 1.263, 1.314, 2.209, 2.280, 2.344, 2.404, 2.462, 2.519, 2.574, 2.628, 2.682, 2.736, 2.789, 2.842, 2.895, 2.948, 3.001, 3.054, 3.107, 3.160, 3.214, 3.267, 3.321, 3.375], // 65 Their Own Dead
    &[0.674, 0.701, 0.729, 0.758, 1.200, 1.247, 1.290, 1.331, 1.371, 1.410, 1.448, 1.486, 1.524, 1.561, 1.599, 1.636, 1.674, 1.712, 1.750, 1.788, 1.826, 1.865, 1.904, 1.943, 1.982, 2.022, 2.062], // 66 Thirst
    &[1.115, 1.159, 1.206, 1.254, 2.557, 2.637, 2.708, 2.775, 2.840, 2.903, 2.965, 3.026, 3.086, 3.145, 3.204, 3.263, 3.322, 3.381, 3.439, 3.498, 3.557, 3.616, 3.675, 3.734, 3.793, 3.853, 3.913], // 67 Landslide
    &[1.051, 1.093, 1.137, 1.183, 1.808, 1.864, 1.914, 1.962, 2.008, 2.052, 2.096, 2.139, 2.181, 2.223, 2.265, 2.307, 2.348, 2.390, 2.431, 2.473, 2.514, 2.556, 2.597, 2.639, 2.681, 2.723, 2.766], // 68 Two Coats
    &[0.559, 0.581, 0.605, 0.629, 0.784, 0.826, 0.864, 0.901, 0.937, 0.972, 1.008, 1.043, 1.079, 1.114, 1.150, 1.186, 1.223, 1.260, 1.297, 1.335, 1.373, 1.412, 1.452, 1.492, 1.532, 1.573, 1.615, 1.657], // 69 Before the Door
    &[0.728, 0.757, 0.787, 0.819, 1.066, 1.098, 1.127, 1.154, 1.180, 1.205, 1.230, 1.255, 1.279, 1.303, 1.326, 1.350, 1.374, 1.397, 1.420, 1.444, 1.467, 1.491, 1.514, 1.538, 1.562, 1.586, 1.609, 1.633], // 70 The Hollow
];

/// How many towers may stand for the third star.
#[rustfmt::skip]
pub const FEW: [usize; 70] = [
    4, 4, 7, 4, 7, 4, 4, 7, 8, 24, 4, 4, 7, 7, 4, 7, 4, 7, 4, 24, 4, 7, 4, 4, 7, 4, 6, 7, 5, 7, 7, 24, 7, 11, 6, 7, 7, 4, 7, 7, 7, 7, 7, 4, 6, 7, 4, 7, 8, 7, 12, 8, 4, 14, 7, 6, 7, 7, 8, 10, 8, 10, 5, 13, 7, 11, 11, 11, 7, 7,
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
    ["railgun", "pulse", "cryo", "mortar", "flamer", "rockets"],
    ["railgun", "pulse", "cryo", "mortar", "flamer", "rockets"],
    ["mortar", "flamer", "rockets", "railgun", "cryo", "tesla"],
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "flak", "cryo", "tesla"],
    ["pulse", "rockets", "flak", "railgun", "cryo", "minelayer"],
    ["pulse", "mortar", "rockets", "flak", "railgun", "cryo"],
    ["mortar", "flamer", "rockets", "flak", "railgun", "cryo"],
    ["pulse", "mortar", "flamer", "rockets", "cryo", "laser"],
    ["mortar", "railgun", "cryo", "tesla", "minelayer", "laser"],
    ["pulse", "flamer", "flak", "cryo", "tesla", "laser"],
    ["pulse", "minelayer", "cryo", "relay", "mortar", "flamer"],
    ["pulse", "mortar", "flak", "railgun", "cryo", "minelayer"],
    ["pulse", "rockets", "flak", "tesla", "laser", "relay"],
    ["pulse", "mortar", "rockets", "flak", "minelayer", "toxin"],
    ["pulse", "flamer", "flak", "railgun", "cryo", "toxin"],
    ["minelayer", "relay", "pulse", "cryo", "mortar", "flamer"],
    ["pulse", "mortar", "rockets", "flak", "tesla", "relay"],
    ["dronepad", "toxin", "relay", "minelayer", "cryo", "pulse"],
    ["mortar", "flak", "cryo", "laser", "relay", "dronepad"],
    ["mortar", "rockets", "flak", "cryo", "tesla", "toxin"],
    ["pulse", "mortar", "railgun", "cryo", "toxin", "dronepad"],
    ["rockets", "flak", "railgun", "minelayer", "relay", "dronepad"],
    ["mortar", "railgun", "tesla", "minelayer", "laser", "relay"],
    ["pulse", "mortar", "flak", "railgun", "cryo", "toxin"],
    ["pulse", "railgun", "cryo", "tesla", "minelayer", "dronepad"],
    ["cryo", "tesla", "minelayer", "laser", "toxin", "dronepad"],
    ["pulse", "mortar", "flamer", "laser", "relay", "toxin"],
    ["pulse", "flamer", "railgun", "tesla", "minelayer", "relay"],
    ["railgun", "tesla", "minelayer", "relay", "toxin", "dronepad"],
    ["flamer", "rockets", "railgun", "cryo", "tesla", "toxin"],
    ["rockets", "railgun", "cryo", "laser", "relay", "dronepad"],
    ["mortar", "flamer", "railgun", "cryo", "laser", "dronepad"],
    ["flak", "cryo", "tesla", "minelayer", "laser", "toxin"],
    ["pulse", "flamer", "rockets", "flak", "cryo", "relay"],
    ["flamer", "flak", "minelayer", "relay", "toxin", "dronepad"],
    ["flamer", "rockets", "cryo", "tesla", "minelayer", "relay"],
    ["pulse", "mortar", "cryo", "relay", "toxin", "dronepad"],
    ["rockets", "flak", "tesla", "laser", "relay", "toxin"],
    ["mortar", "flak", "railgun", "cryo", "laser", "toxin"],
    ["pulse", "mortar", "rockets", "railgun", "cryo", "minelayer"],
    ["minelayer", "pulse", "mortar", "flamer", "rockets", "flak"],
    ["mortar", "flamer", "cryo", "laser", "relay", "toxin"],
    ["flamer", "rockets", "cryo", "minelayer", "laser", "dronepad"],
    ["pulse", "rockets", "minelayer", "relay", "toxin", "dronepad"],
    ["pulse", "flamer", "rockets", "flak", "cryo", "toxin"],
    ["flamer", "railgun", "cryo", "tesla", "relay", "dronepad"],
    ["flamer", "rockets", "tesla", "minelayer", "relay", "toxin"],
    ["pulse", "rockets", "flak", "cryo", "minelayer", "laser"],
    ["pulse", "flamer", "tesla", "minelayer", "relay", "toxin"],
    ["flak", "railgun", "cryo", "tesla", "laser", "relay"],
    ["mortar", "flamer", "flak", "railgun", "minelayer", "laser"],
    ["pulse", "cryo", "tesla", "minelayer", "laser", "dronepad"],
    ["pulse", "flamer", "railgun", "minelayer", "laser", "dronepad"],
    ["flak", "railgun", "tesla", "minelayer", "laser", "relay"],
    ["mortar", "flamer", "railgun", "cryo", "tesla", "toxin"],
    ["rockets", "flak", "cryo", "tesla", "minelayer", "dronepad"],
    ["railgun", "cryo", "minelayer", "relay", "toxin", "dronepad"],
    ["flamer", "flak", "cryo", "tesla", "minelayer", "toxin"],
    ["flamer", "rockets", "flak", "tesla", "minelayer", "toxin"],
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
    ["pulse", "mortar", "flamer", "rockets", "flak", "railgun"],
    ["pulse", "mortar", "flamer", "rockets", "railgun", "cryo"],
    ["pulse", "mortar", "flamer", "rockets", "railgun", "cryo"],
    ["pulse", "flamer", "flak", "railgun", "cryo", "tesla"],
    ["pulse", "mortar", "flamer", "rockets", "cryo", "tesla"],
    ["pulse", "mortar", "flamer", "flak", "cryo", "minelayer"],
    ["pulse", "mortar", "rockets", "flak", "cryo", "minelayer"],
    ["pulse", "mortar", "flamer", "rockets", "railgun", "cryo"],
    ["mortar", "flamer", "rockets", "railgun", "cryo", "laser"],
    ["mortar", "rockets", "railgun", "tesla", "minelayer", "laser"],
    ["pulse", "flamer", "rockets", "flak", "cryo", "tesla"],
    ["pulse", "flamer", "rockets", "railgun", "cryo", "laser"],
    ["pulse", "mortar", "rockets", "flak", "laser", "relay"],
    ["pulse", "flamer", "flak", "railgun", "tesla", "relay"],
    ["pulse", "mortar", "railgun", "cryo", "relay", "toxin"],
    ["pulse", "rockets", "cryo", "tesla", "laser", "relay"],
    ["pulse", "mortar", "flamer", "flak", "tesla", "relay"],
    ["pulse", "mortar", "rockets", "flak", "cryo", "relay"],
    ["mortar", "cryo", "minelayer", "laser", "relay", "toxin"],
    ["pulse", "mortar", "flamer", "railgun", "relay", "dronepad"],
    ["pulse", "mortar", "cryo", "minelayer", "laser", "relay"],
    ["minelayer", "toxin", "pulse", "mortar", "flamer", "rockets"],
    ["rockets", "cryo", "minelayer", "laser", "relay", "dronepad"],
    ["flamer", "rockets", "railgun", "cryo", "minelayer", "relay"],
    ["pulse", "railgun", "cryo", "tesla", "relay", "dronepad"],
    ["pulse", "mortar", "cryo", "minelayer", "relay", "toxin"],
    ["pulse", "flak", "railgun", "laser", "relay", "toxin"],
    ["flamer", "rockets", "railgun", "tesla", "relay", "dronepad"],
    ["pulse", "cryo", "tesla", "minelayer", "relay", "dronepad"],
    ["pulse", "rockets", "railgun", "minelayer", "laser", "relay"],
    ["minelayer", "tesla", "cryo", "relay", "pulse", "mortar"],
    ["mortar", "rockets", "flak", "cryo", "minelayer", "toxin"],
    ["mortar", "flamer", "cryo", "tesla", "laser", "relay"],
    ["pulse", "flamer", "rockets", "tesla", "laser", "relay"],
    ["minelayer", "railgun", "laser", "relay", "cryo", "pulse"],
    ["pulse", "rockets", "railgun", "cryo", "minelayer", "relay"],
    ["pulse", "rockets", "flak", "tesla", "relay", "toxin"],
    ["mortar", "rockets", "railgun", "cryo", "relay", "toxin"],
    ["pulse", "railgun", "cryo", "minelayer", "laser", "relay"],
    ["pulse", "flamer", "rockets", "railgun", "laser", "relay"],
    ["rockets", "railgun", "cryo", "minelayer", "laser", "dronepad"],
    ["rockets", "cryo", "tesla", "minelayer", "relay", "toxin"],
    ["mortar", "rockets", "flak", "cryo", "tesla", "relay"],
    ["rockets", "flak", "railgun", "cryo", "minelayer", "laser"],
    ["rockets", "flak", "railgun", "tesla", "minelayer", "relay"],
    ["pulse", "flamer", "cryo", "tesla", "minelayer", "laser"],
    ["pulse", "mortar", "flamer", "relay", "toxin", "dronepad"],
    ["pulse", "railgun", "cryo", "minelayer", "relay", "dronepad"],
    ["pulse", "railgun", "cryo", "tesla", "minelayer", "relay"],
    ["pulse", "flamer", "cryo", "minelayer", "relay", "dronepad"],
    ["pulse", "railgun", "cryo", "tesla", "minelayer", "relay"],
    ["pulse", "flak", "cryo", "minelayer", "relay", "toxin"],
    ["flamer", "rockets", "flak", "cryo", "relay", "toxin"],
    ["rockets", "railgun", "cryo", "tesla", "laser", "relay"],
    ["flamer", "rockets", "flak", "railgun", "cryo", "relay"],
    ["pulse", "minelayer", "relay", "railgun", "cryo", "mortar"],
    ["pulse", "flamer", "railgun", "cryo", "laser", "relay"],
    ["pulse", "flamer", "railgun", "cryo", "laser", "relay"],
    ["mortar", "rockets", "railgun", "cryo", "relay", "toxin"],
    ["rockets", "flak", "railgun", "cryo", "minelayer", "laser"],
];
