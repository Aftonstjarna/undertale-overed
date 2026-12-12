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
    || keyboard_check_pressed(vk_enter)
    || keyboard_check_pressed(vk_escape)
    || (keyboard_check_pressed(vk_up) && !obj_time.j_fu)
    || (keyboard_check_pressed(vk_down) && !obj_time.j_fd)
    || (keyboard_check_pressed(vk_left) && !obj_time.j_fl)
    || (keyboard_check_pressed(vk_right) && !obj_time.j_fr);

if (kb_active)
{
    global.mod_last_input = 0;
}

// Scan modern gamepad_* slots (XInput 0..3, DirectInput 4..11)
var gp_max = gamepad_get_device_count();
var first_connected = -1;
var active_slot = -1;

for (var i = 0; i < gp_max; i += 1)
{
    if (gamepad_is_connected(i))
    {
        if (first_connected < 0)
        {
            first_connected = i;
        }
        var has_input = gamepad_button_check_any(i)
            || gamepad_button_check(i, gp_padu)
            || gamepad_button_check(i, gp_padd)
            || gamepad_button_check(i, gp_padl)
            || gamepad_button_check(i, gp_padr)
            || gamepad_button_value(i, gp_shoulderlb) > 0.35
            || gamepad_button_value(i, gp_shoulderrb) > 0.35
            || abs(gamepad_axis_value(i, gp_axislh)) > 0.35
            || abs(gamepad_axis_value(i, gp_axislv)) > 0.35;
        if (has_input)
        {
            active_slot = i;
            break;
        }
    }
}

if (active_slot >= 0)
{
    global.mod_gp_slot = active_slot;
    global.mod_last_input = 1;
}
else if (global.mod_gp_slot < 0 || !gamepad_is_connected(global.mod_gp_slot))
{
    global.mod_gp_slot = first_connected;
}

var cur_slot = global.mod_gp_slot;
if (cur_slot < 0 && global.osflavor >= 4)
{
    cur_slot = 0;
}
if (cur_slot >= 0)
{
    global.mod_gp_lt_cur = (gamepad_button_value(cur_slot, gp_shoulderlb) > 0.35);
    global.mod_gp_rt_cur = (gamepad_button_value(cur_slot, gp_shoulderrb) > 0.35);
}
else
{
    global.mod_gp_lt_cur = 0;
    global.mod_gp_rt_cur = 0;
}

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
