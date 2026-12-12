// Returns whether controller button or analog trigger argument1 was pressed this step on slot argument0.
var slot = argument0;
var btn = argument1;
if (slot < 0 || btn < 0)
{
    return 0;
}
if (btn == gp_shoulderlb)
{
    if (gamepad_button_check_pressed(slot, btn))
    {
        return 1;
    }
    if (gamepad_button_value(slot, btn) > 0.35 && !global.mod_gp_lt_prev)
    {
        return 1;
    }
    return 0;
}
if (btn == gp_shoulderrb)
{
    if (gamepad_button_check_pressed(slot, btn))
    {
        return 1;
    }
    if (gamepad_button_value(slot, btn) > 0.35 && !global.mod_gp_rt_prev)
    {
        return 1;
    }
    return 0;
}
return gamepad_button_check_pressed(slot, btn);
