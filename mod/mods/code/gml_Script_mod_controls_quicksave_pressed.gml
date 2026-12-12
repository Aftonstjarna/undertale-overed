// Returns 1 if any mapped Quicksave key or controller button was pressed this step.
if (global.mod_kb_quicksave > 0 && keyboard_check_pressed(global.mod_kb_quicksave))
{
    return 1;
}
if (global.osflavor >= 4)
{
    if (mod_controls_gp_pressed(0, global.mod_gp_quicksave))
    {
        return 1;
    }
}
else if (global.mod_gp_slot >= 0)
{
    if (mod_controls_gp_pressed(global.mod_gp_slot, global.mod_gp_quicksave))
    {
        return 1;
    }
}
else if (obj_time.j_ch > 0 && global.mod_leg_quicksave > 0)
{
    if (global.mod_leg_qs_cur && !global.mod_leg_qs_prev)
    {
        return 1;
    }
}
return 0;
