// Resets all keyboard and controller action bindings to defaults and saves config.ini.
global.mod_kb_b0 = ord("Z");
global.mod_kb_b1 = ord("X");
global.mod_kb_b2 = ord("C");
global.mod_kb_sprint = vk_shift;
global.mod_kb_quicksave = vk_f5;
global.mod_kb_up = vk_up;
global.mod_kb_down = vk_down;
global.mod_kb_left = vk_left;
global.mod_kb_right = vk_right;

global.mod_gp_b0 = gp_face1;
global.mod_gp_b1 = gp_face2;
global.mod_gp_b2 = gp_face4;
global.mod_gp_sprint = gp_face2;
global.mod_gp_quicksave = -1;
global.mod_leg_sprint = -1;
global.mod_leg_quicksave = -1;

if (global.osflavor <= 2)
{
    global.button0 = 2;
    global.button1 = 1;
    global.button2 = 4;
}
else
{
    global.button0 = gp_face1;
    global.button1 = gp_face2;
    global.button2 = gp_face4;
}

mod_prompts_save();
