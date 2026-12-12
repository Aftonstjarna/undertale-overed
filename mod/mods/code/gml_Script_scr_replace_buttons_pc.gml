var str = argument0;
if (mod_prompts_effective_style() == 0)
{
    str = string_replace_all(str, "\*Z", "[" + mod_controls_key_name(global.mod_kb_b0) + "]");
    str = string_replace_all(str, "\*X", "[" + mod_controls_key_name(global.mod_kb_b1) + "]");
    str = string_replace_all(str, "\*C", "[" + mod_controls_key_name(global.mod_kb_b2) + "]");
    str = string_replace_all(str, "\*S", "[" + mod_controls_key_name(global.mod_kb_sprint) + "]");
    str = string_replace_all(str, "\*Q", "[" + mod_controls_key_name(global.mod_kb_quicksave) + "]");
    var k_left = scr_gettext("key_left");
    if (global.mod_kb_left > 0 && global.mod_kb_left != vk_left) k_left = "[" + mod_controls_key_name(global.mod_kb_left) + "]";
    var k_right = scr_gettext("key_right");
    if (global.mod_kb_right > 0 && global.mod_kb_right != vk_right) k_right = "[" + mod_controls_key_name(global.mod_kb_right) + "]";
    str = string_replace_all(str, "\*A", k_left);
    str = string_replace_all(str, "\*D", k_right);
}
return str;
