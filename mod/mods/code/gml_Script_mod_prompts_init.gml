global.mod_prompt_override = 0;
global.mod_last_input = 0;
global.mod_auto_style = 1;
global.mod_gp_slot = -1;
global.mod_gp_b0 = gp_face1;
global.mod_gp_b1 = gp_face2;
global.mod_gp_b2 = gp_face4;
global.mod_sprint_enabled = 1;
global.mod_quicksave_toast_timer = 0;
global.mod_ach_cursor = 0;
global.mod_ach_scroll = 0;

if (ossafe_file_exists("config.ini"))
{
    ossafe_ini_open("config.ini");
    global.mod_prompt_override = clamp(floor(ini_read_real("Mod", "prompt_override", 0)), 0, 6);
    global.mod_gp_b0 = ini_read_real("Mod", "gp_b0", gp_face1);
    global.mod_gp_b1 = ini_read_real("Mod", "gp_b1", gp_face2);
    global.mod_gp_b2 = ini_read_real("Mod", "gp_b2", gp_face4);
    global.mod_sprint_enabled = (ini_read_real("Mod", "sprint_enabled", 1) != 0);
    ossafe_ini_close();
}
