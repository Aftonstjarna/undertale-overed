// Returns 1 if any mapped Sprint key or controller button is currently held.
if (global.mod_kb_sprint > 0 && keyboard_check(global.mod_kb_sprint))
{
    return 1;
}
if (global.osflavor >= 4)
{
    if (mod_controls_gp_check(0, global.mod_gp_sprint))
    {
        return 1;
    }
}
else if (global.mod_gp_slot >= 0)
{
    if (mod_controls_gp_check(global.mod_gp_slot, global.mod_gp_sprint))
    {
        return 1;
    }
}
else if (obj_time.j_ch > 0)
{
    if (joystick_check_button(obj_time.j_ch, global.button1))
    {
        return 1;
    }
}
return 0;
