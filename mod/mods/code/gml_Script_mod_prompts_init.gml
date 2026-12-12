global.mod_prompt_override = 0;
global.mod_last_input = 0;
global.mod_auto_style = 1;
global.mod_gp_slot = -1;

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

global.mod_gp_lt_prev = 0;
global.mod_gp_lt_cur = 0;
global.mod_gp_rt_prev = 0;
global.mod_gp_rt_cur = 0;
for (var gbi = 0; gbi < 12; gbi += 1)
{
    global.mod_gp_btn_prev[gbi] = 0;
    global.mod_gp_btn_cur[gbi] = 0;
}
global.mod_leg_qs_prev = 0;
global.mod_leg_qs_cur = 0;

global.mod_mv_u = 0;
global.mod_mv_d = 0;
global.mod_mv_l = 0;
global.mod_mv_r = 0;
global.mod_mv_u_p = 0;
global.mod_mv_d_p = 0;
global.mod_mv_l_p = 0;
global.mod_mv_r_p = 0;

global.mod_map_cursor = 0;
global.mod_map_scroll = 0;
global.mod_map_listening = 0;
global.mod_map_wait_release = 0;
global.mod_map_timer = 0;
global.mod_map_cooldown = 0;

global.mod_sprint_enabled = 1;
global.mod_fullscreen = 0;
global.mod_title_overlay = 1;
global.mod_display_mode = 1;
global.mod_60fps = 1;
global.mod_visible_armor = 1;
global.mod_bug_fixes = 1;

global.mod_60fps_active = 0;
global.mod_60fps_sub = 0;
global.mod_60fps_last_room = -1;
global.mod_60fps_cam_px = 0;
global.mod_60fps_cam_py = 0;
global.mod_60fps_cam_lx = 0;
global.mod_60fps_cam_ly = 0;
global.mod_60fps_cam_has_prev = 0;
global.mod_display_last_mode = -1;
global.mod_display_wide_active = 0;
global.mod_opt_cursor = 0;

global.mod_quicksave_toast_timer = 0;
global.mod_ach_cursor = 0;
global.mod_ach_scroll = 0;

mod_console_text_init();

if (ossafe_file_exists("config.ini"))
{
    ossafe_ini_open("config.ini");
    global.mod_prompt_override = clamp(floor(ini_read_real("Mod", "prompt_override", 0)), 0, 6);
    global.mod_kb_b0 = ini_read_real("Mod", "kb_b0", ord("Z"));
    global.mod_kb_b1 = ini_read_real("Mod", "kb_b1", ord("X"));
    global.mod_kb_b2 = ini_read_real("Mod", "kb_b2", ord("C"));
    global.mod_kb_sprint = ini_read_real("Mod", "kb_sprint", vk_shift);
    global.mod_kb_quicksave = ini_read_real("Mod", "kb_quicksave", vk_f5);
    global.mod_kb_up = ini_read_real("Mod", "kb_up", vk_up);
    global.mod_kb_down = ini_read_real("Mod", "kb_down", vk_down);
    global.mod_kb_left = ini_read_real("Mod", "kb_left", vk_left);
    global.mod_kb_right = ini_read_real("Mod", "kb_right", vk_right);
    global.mod_gp_b0 = ini_read_real("Mod", "gp_b0", gp_face1);
    global.mod_gp_b1 = ini_read_real("Mod", "gp_b1", gp_face2);
    global.mod_gp_b2 = ini_read_real("Mod", "gp_b2", gp_face4);
    global.mod_gp_sprint = ini_read_real("Mod", "gp_sprint", gp_face2);
    global.mod_gp_quicksave = ini_read_real("Mod", "gp_quicksave", -1);
    global.mod_leg_sprint = ini_read_real("Mod", "leg_sprint", -1);
    global.mod_leg_quicksave = ini_read_real("Mod", "leg_quicksave", -1);
    global.mod_sprint_enabled = (ini_read_real("Mod", "sprint_enabled", 1) != 0);
    global.mod_fullscreen = (ini_read_real("Mod", "fullscreen", 0) != 0);
    global.mod_title_overlay = (ini_read_real("Mod", "title_overlay", 1) != 0);
    global.mod_display_mode = clamp(floor(ini_read_real("Mod", "display_mode", 1)), 0, 2);
    global.mod_60fps = (ini_read_real("Mod", "fps_60", 1) != 0);
    global.mod_visible_armor = (ini_read_real("Mod", "visible_armor", 1) != 0);
    global.mod_bug_fixes = (ini_read_real("Mod", "bug_fixes", 1) != 0);
    ossafe_ini_close();
}
