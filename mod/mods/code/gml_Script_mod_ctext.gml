var idx = argument0;
if (!variable_global_exists("mod_ctext_ready"))
    mod_console_text_init();
if (!variable_global_exists("mod_ctext_count"))
    return "";
if (idx < 0 || idx >= global.mod_ctext_count)
    return "";
return global.mod_ctext[idx];
