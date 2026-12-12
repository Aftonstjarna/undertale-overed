if (keyboard_check(ord("A")))
    return 1;
var gp = -1;
if (variable_global_exists("mod_gp_slot") && global.mod_gp_slot >= 0)
    gp = global.mod_gp_slot;
else if (obj_time.j_ch > 0 && gamepad_is_connected(obj_time.j_ch - 1))
    gp = obj_time.j_ch - 1;
if (gp >= 0)
{
    if (gamepad_axis_value(gp, gp_axislh) <= -0.5 || gamepad_button_check(gp, gp_padl))
        return 1;
}
return 0;
