// Returns 1 if controller button or analog trigger argument0 is held on any connected non-ignored slot.
var btn = argument0;
if (btn < 0)
{
    return 0;
}
var gp_max = gamepad_get_device_count();
if (gp_max > 12)
{
    gp_max = 12;
}
for (var s = 0; s < gp_max; s += 1)
{
    if (gamepad_is_connected(s) && !mod_controls_gp_is_ignored(s))
    {
        if (mod_controls_gp_check(s, btn))
        {
            return 1;
        }
    }
}
return 0;
