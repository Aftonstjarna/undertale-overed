ossafe_ini_open("config.ini");
ini_write_real("Mod", "prompt_override", global.mod_prompt_override);
ini_write_real("Mod", "gp_b0", global.mod_gp_b0);
ini_write_real("Mod", "gp_b1", global.mod_gp_b1);
ini_write_real("Mod", "gp_b2", global.mod_gp_b2);
ini_write_real("Mod", "sprint_enabled", global.mod_sprint_enabled);
ossafe_ini_close();
