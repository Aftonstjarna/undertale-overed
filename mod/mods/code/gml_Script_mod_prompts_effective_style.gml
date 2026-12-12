if (global.osflavor >= 4)
{
    return 2;
}
if (global.mod_prompt_override > 0)
{
    return global.mod_prompt_override - 1;
}
if (global.mod_last_input == 1 && (global.mod_gp_slot >= 0 || obj_time.j_ch > 0))
{
    return global.mod_auto_style;
}
return 0;
