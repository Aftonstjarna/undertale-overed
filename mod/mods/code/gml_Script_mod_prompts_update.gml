if (global.mod_quicksave_toast_timer > 0)
{
    global.mod_quicksave_toast_timer -= 1;
}

global.mod_gp_lt_prev = global.mod_gp_lt_cur;
global.mod_gp_rt_prev = global.mod_gp_rt_cur;

// Check real keyboard input BEFORE obj_time_Step_1 synthesizes arrow keys from gamepad
var kb_active = (global.mod_kb_b0 > 0 && keyboard_check_pressed(global.mod_kb_b0))
    || (global.mod_kb_b1 > 0 && keyboard_check_pressed(global.mod_kb_b1))
    || (global.mod_kb_b2 > 0 && keyboard_check_pressed(global.mod_kb_b2))
    || (global.mod_kb_sprint > 0 && keyboard_check_pressed(global.mod_kb_sprint))
    || (global.mod_kb_quicksave > 0 && keyboard_check_pressed(global.mod_kb_quicksave))
    || (global.mod_kb_up > 0 && keyboard_check_pressed(global.mod_kb_up) && !obj_time.j_fu)
    || (global.mod_kb_down > 0 && keyboard_check_pressed(global.mod_kb_down) && !obj_time.j_fd)
    || (global.mod_kb_left > 0 && keyboard_check_pressed(global.mod_kb_left) && !obj_time.j_fl)
    || (global.mod_kb_right > 0 && keyboard_check_pressed(global.mod_kb_right) && !obj_time.j_fr)
    || keyboard_check_pressed(vk_enter)
    || keyboard_check_pressed(vk_escape)
    || (keyboard_check_pressed(vk_up) && !obj_time.j_fu && !global.mod_mv_u)
    || (keyboard_check_pressed(vk_down) && !obj_time.j_fd && !global.mod_mv_d)
    || (keyboard_check_pressed(vk_left) && !obj_time.j_fl && !global.mod_mv_l)
    || (keyboard_check_pressed(vk_right) && !obj_time.j_fr && !global.mod_mv_r);

if (kb_active)
{
    global.mod_last_input = 0;
}

// Scan modern gamepad_* slots (XInput 0..3, DirectInput 4..11)
var gp_max = gamepad_get_device_count();
if (gp_max > 12)
{
    gp_max = 12;
}
var first_connected = -1;
var active_xi_btn_slot = -1;
var active_xi_axis_slot = -1;
var active_di_btn_slot = -1;

for (var i = 0; i < gp_max; i += 1)
{
    if (gamepad_is_connected(i) && !mod_controls_gp_is_ignored(i))
    {
        if (first_connected < 0)
        {
            first_connected = i;
        }
        var btn_hit = gamepad_button_check_any(i)
            || gamepad_button_check(i, gp_padu)
            || gamepad_button_check(i, gp_padd)
            || gamepad_button_check(i, gp_padl)
            || gamepad_button_check(i, gp_padr)
            || (i < 4 && gamepad_button_value(i, gp_shoulderlb) > 0.55)
            || (i < 4 && gamepad_button_value(i, gp_shoulderrb) > 0.55);
        var axis_hit = (i < 4)
            && (abs(gamepad_axis_value(i, gp_axislh)) > 0.45
                || abs(gamepad_axis_value(i, gp_axislv)) > 0.45);
        if (i < 4)
        {
            if (btn_hit && active_xi_btn_slot < 0)
            {
                active_xi_btn_slot = i;
            }
            else if (axis_hit && active_xi_axis_slot < 0)
            {
                active_xi_axis_slot = i;
            }
        }
        else if (btn_hit && active_di_btn_slot < 0)
        {
            active_di_btn_slot = i;
        }
    }
}

var active_slot = active_xi_btn_slot;
if (active_slot < 0)
{
    active_slot = active_xi_axis_slot;
}
if (active_slot < 0)
{
    active_slot = active_di_btn_slot;
}

if (active_slot >= 0)
{
    global.mod_gp_slot = active_slot;
    global.mod_last_input = 1;
}
else if (global.mod_gp_slot < 0 || !gamepad_is_connected(global.mod_gp_slot) || mod_controls_gp_is_ignored(global.mod_gp_slot))
{
    global.mod_gp_slot = first_connected;
}

var cur_slot = global.mod_gp_slot;
if (cur_slot < 0 && global.osflavor >= 4)
{
    cur_slot = 0;
}
var gp_btns;
gp_btns[0] = gp_face1;
gp_btns[1] = gp_face2;
gp_btns[2] = gp_face3;
gp_btns[3] = gp_face4;
gp_btns[4] = gp_shoulderl;
gp_btns[5] = gp_shoulderlb;
gp_btns[6] = gp_shoulderr;
gp_btns[7] = gp_shoulderrb;
gp_btns[8] = gp_stickl;
gp_btns[9] = gp_stickr;
gp_btns[10] = gp_select;
gp_btns[11] = gp_start;

if (cur_slot >= 0)
{
    global.mod_gp_lt_cur = (cur_slot < 4 && gamepad_button_value(cur_slot, gp_shoulderlb) > 0.55);
    global.mod_gp_rt_cur = (cur_slot < 4 && gamepad_button_value(cur_slot, gp_shoulderrb) > 0.55);
    for (var gbi = 0; gbi < 12; gbi += 1)
    {
        global.mod_gp_btn_prev[gbi] = global.mod_gp_btn_cur[gbi];
        global.mod_gp_btn_cur[gbi] = mod_controls_gp_check(cur_slot, gp_btns[gbi]);
    }
}
else
{
    global.mod_gp_lt_cur = 0;
    global.mod_gp_rt_cur = 0;
    for (var gbi2 = 0; gbi2 < 12; gbi2 += 1)
    {
        global.mod_gp_btn_prev[gbi2] = global.mod_gp_btn_cur[gbi2];
        global.mod_gp_btn_cur[gbi2] = 0;
    }
}

global.mod_leg_qs_prev = global.mod_leg_qs_cur;
global.mod_leg_qs_cur = (obj_time.j_ch > 0 && global.mod_leg_quicksave > 0 && joystick_check_button(obj_time.j_ch, global.mod_leg_quicksave));

if (global.mod_gp_slot >= 0)
{
    var desc = string_lower(gamepad_get_description(global.mod_gp_slot));
    if (string_pos("dualsense", desc) > 0
        || string_pos("dualshock", desc) > 0
        || string_pos("wireless controller", desc) > 0
        || string_pos("playstation", desc) > 0
        || string_pos("ps4", desc) > 0
        || string_pos("ps5", desc) > 0
        || string_pos("ps3", desc) > 0
        || string_pos("sony", desc) > 0)
    {
        global.mod_auto_style = 2;
    }
    else if (string_pos("nintendo", desc) > 0
        || string_pos("switch", desc) > 0
        || string_pos("pro controller", desc) > 0
        || string_pos("joy-con", desc) > 0
        || string_pos("joycon", desc) > 0
        || string_pos("wii", desc) > 0
        || string_pos("gamecube", desc) > 0)
    {
        global.mod_auto_style = 3;
    }
    else if (string_pos("steam deck", desc) > 0
        || string_pos("valve", desc) > 0
        || string_pos("neptune", desc) > 0)
    {
        global.mod_auto_style = 4;
    }
    else if (string_pos("xbox", desc) > 0
        || string_pos("xinput", desc) > 0
        || string_pos("x-box", desc) > 0
        || string_pos("360", desc) > 0
        || string_pos("microsoft", desc) > 0)
    {
        global.mod_auto_style = 1;
    }
    else
    {
        global.mod_auto_style = 5;
    }
}
else if (obj_time.j_ch > 0)
{
    var leg_active = joystick_check_button(obj_time.j_ch, global.button0)
        || joystick_check_button(obj_time.j_ch, global.button1)
        || joystick_check_button(obj_time.j_ch, global.button2)
        || obj_time.j_fu || obj_time.j_fd || obj_time.j_fl || obj_time.j_fr;
    if (leg_active)
    {
        global.mod_last_input = 1;
    }
    global.mod_auto_style = 5;
}
else
{
    global.mod_last_input = 0;
}
