// Returns whether controller button or analog trigger argument1 was pressed this step on slot argument0.
var slot = argument0;
var btn = argument1;
if (slot < 0 || btn < 0)
{
    return 0;
}
var cur_slot = global.mod_gp_slot;
if (cur_slot < 0 && global.osflavor >= 4)
{
    cur_slot = 0;
}
if (slot == cur_slot)
{
    var idx = -1;
    if (btn == gp_face1) idx = 0;
    else if (btn == gp_face2) idx = 1;
    else if (btn == gp_face3) idx = 2;
    else if (btn == gp_face4) idx = 3;
    else if (btn == gp_shoulderl) idx = 4;
    else if (btn == gp_shoulderlb) idx = 5;
    else if (btn == gp_shoulderr) idx = 6;
    else if (btn == gp_shoulderrb) idx = 7;
    else if (btn == gp_stickl) idx = 8;
    else if (btn == gp_stickr) idx = 9;
    else if (btn == gp_select) idx = 10;
    else if (btn == gp_start) idx = 11;
    if (idx >= 0 && global.mod_gp_btn_cur[idx] && !global.mod_gp_btn_prev[idx])
    {
        return 1;
    }
}
if (btn == gp_shoulderlb)
{
    if (gamepad_button_check_pressed(slot, btn))
    {
        return 1;
    }
    if (slot < 4 && gamepad_button_value(slot, btn) > 0.55 && !global.mod_gp_lt_prev)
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
    if (slot < 4 && gamepad_button_value(slot, btn) > 0.55 && !global.mod_gp_rt_prev)
    {
        return 1;
    }
    return 0;
}
return gamepad_button_check_pressed(slot, btn);
