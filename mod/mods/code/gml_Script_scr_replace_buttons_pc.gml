var str = argument0;
if (mod_prompts_effective_style() == 0)
{
    str = string_replace_all(str, "\*Z", "[" + mod_controls_key_name(global.mod_kb_b0) + "]");
    str = string_replace_all(str, "\*X", "[" + mod_controls_key_name(global.mod_kb_b1) + "]");
    str = string_replace_all(str, "\*C", "[" + mod_controls_key_name(global.mod_kb_b2) + "]");
    str = string_replace_all(str, "\*S", "[" + mod_controls_key_name(global.mod_kb_sprint) + "]");
    str = string_replace_all(str, "\*Q", "[" + mod_controls_key_name(global.mod_kb_quicksave) + "]");
    str = string_replace_all(str, "\*A", scr_gettext("key_left"));
    str = string_replace_all(str, "\*D", scr_gettext("key_right"));
}
return str;
