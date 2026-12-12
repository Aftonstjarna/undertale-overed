// Returns whether controller button or analog trigger argument1 is held on slot argument0.
var slot = argument0;
var btn = argument1;
if (slot < 0 || btn < 0)
{
    return 0;
}
if (gamepad_button_check(slot, btn))
{
    return 1;
}
if (btn == gp_shoulderlb || btn == gp_shoulderrb)
{
    if (slot < 4 && gamepad_button_value(slot, btn) > 0.35)
    {
        return 1;
    }
}
return 0;
