// Synthesizes arrow key states for remapped keyboard movement keys.
global.mod_mv_u_p = global.mod_mv_u;
global.mod_mv_d_p = global.mod_mv_d;
global.mod_mv_l_p = global.mod_mv_l;
global.mod_mv_r_p = global.mod_mv_r;

var allow = (!global.mod_map_listening && global.mod_map_cooldown <= 0 && !instance_exists(obj_essaystuff) && !instance_exists(obj_hearthalf));
if (allow && variable_global_exists("mod_bug_fixes") && global.mod_bug_fixes && !window_has_focus())
{
    allow = 0;
}

var new_u = 0;
var new_d = 0;
var new_l = 0;
var new_r = 0;

if (allow)
{
    if (global.mod_kb_up > 0 && global.mod_kb_up != vk_up && global.mod_kb_up != vk_down && global.mod_kb_up != vk_left && global.mod_kb_up != vk_right)
        new_u = keyboard_check(global.mod_kb_up);
    if (global.mod_kb_down > 0 && global.mod_kb_down != vk_up && global.mod_kb_down != vk_down && global.mod_kb_down != vk_left && global.mod_kb_down != vk_right)
        new_d = keyboard_check(global.mod_kb_down);
    if (global.mod_kb_left > 0 && global.mod_kb_left != vk_up && global.mod_kb_left != vk_down && global.mod_kb_left != vk_left && global.mod_kb_left != vk_right)
        new_l = keyboard_check(global.mod_kb_left);
    if (global.mod_kb_right > 0 && global.mod_kb_right != vk_up && global.mod_kb_right != vk_down && global.mod_kb_right != vk_left && global.mod_kb_right != vk_right)
        new_r = keyboard_check(global.mod_kb_right);
}

global.mod_mv_u = new_u;
global.mod_mv_d = new_d;
global.mod_mv_l = new_l;
global.mod_mv_r = new_r;

if (new_u && (!global.mod_mv_u_p || (obj_time.j_fu_p && !obj_time.j_fu)))
    keyboard_key_press(vk_up);
else if (!new_u && global.mod_mv_u_p && !obj_time.j_fu)
    keyboard_key_release(vk_up);

if (new_d && (!global.mod_mv_d_p || (obj_time.j_fd_p && !obj_time.j_fd)))
    keyboard_key_press(vk_down);
else if (!new_d && global.mod_mv_d_p && !obj_time.j_fd)
    keyboard_key_release(vk_down);

if (new_l && (!global.mod_mv_l_p || (obj_time.j_fl_p && !obj_time.j_fl)))
    keyboard_key_press(vk_left);
else if (!new_l && global.mod_mv_l_p && !obj_time.j_fl)
    keyboard_key_release(vk_left);

if (new_r && (!global.mod_mv_r_p || (obj_time.j_fr_p && !obj_time.j_fr)))
    keyboard_key_press(vk_right);
else if (!new_r && global.mod_mv_r_p && !obj_time.j_fr)
    keyboard_key_release(vk_right);
