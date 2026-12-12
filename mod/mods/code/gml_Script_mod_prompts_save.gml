ossafe_ini_open("config.ini");
ini_write_real("Mod", "prompt_override", global.mod_prompt_override);
ini_write_real("Mod", "kb_b0", global.mod_kb_b0);
ini_write_real("Mod", "kb_b1", global.mod_kb_b1);
ini_write_real("Mod", "kb_b2", global.mod_kb_b2);
ini_write_real("Mod", "kb_sprint", global.mod_kb_sprint);
ini_write_real("Mod", "kb_quicksave", global.mod_kb_quicksave);
ini_write_real("Mod", "kb_up", global.mod_kb_up);
ini_write_real("Mod", "kb_down", global.mod_kb_down);
ini_write_real("Mod", "kb_left", global.mod_kb_left);
ini_write_real("Mod", "kb_right", global.mod_kb_right);
ini_write_real("Mod", "gp_b0", global.mod_gp_b0);
ini_write_real("Mod", "gp_b1", global.mod_gp_b1);
ini_write_real("Mod", "gp_b2", global.mod_gp_b2);
ini_write_real("Mod", "gp_sprint", global.mod_gp_sprint);
ini_write_real("Mod", "gp_quicksave", global.mod_gp_quicksave);
ini_write_real("Mod", "leg_sprint", global.mod_leg_sprint);
ini_write_real("Mod", "leg_quicksave", global.mod_leg_quicksave);
ini_write_real("Mod", "sprint_enabled", global.mod_sprint_enabled);
ini_write_real("Mod", "fullscreen", global.mod_fullscreen);
ini_write_real("Mod", "title_overlay", global.mod_title_overlay);
ini_write_real("Mod", "display_mode", global.mod_display_mode);
ini_write_real("Mod", "fps_60", global.mod_60fps);
ini_write_real("Mod", "visible_armor", global.mod_visible_armor);
ini_write_real("Mod", "bug_fixes", global.mod_bug_fixes);
if (instance_exists(obj_time) && obj_time.j_ch > 0)
{
    ini_write_real("joypad1", "b0", global.button0);
    ini_write_real("joypad1", "b1", global.button1);
    ini_write_real("joypad1", "b2", global.button2);
}
if (variable_global_exists("screen_border_id"))
    ini_write_real("General", "sb", global.screen_border_id);
ossafe_ini_close();
