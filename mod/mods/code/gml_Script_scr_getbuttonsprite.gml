// Returns dynamic button sprite for control token argument0 ("Z","X","C","S","Q","A","D") and size type argument1.
var control = argument0;
var type = argument1;
var style = mod_prompts_effective_style();

if (style == 0)
{
    return noone;
}

if (control == "A")
{
    if (style == 1) return button_xbox_dpad_l;
    if (style == 2)
    {
        if (os_type == os_psvita) return button_vita_dpad_l;
        return button_ps4_dpad_l;
    }
    if (style == 3) return button_nsw_dpad_l;
    if (style == 4) return button_deck_dpad_l;
    return button_gen_dpad_l;
}
if (control == "D")
{
    if (style == 1) return button_xbox_dpad_r;
    if (style == 2)
    {
        if (os_type == os_psvita) return button_vita_dpad_r;
        return button_ps4_dpad_r;
    }
    if (style == 3) return button_nsw_dpad_r;
    if (style == 4) return button_deck_dpad_r;
    return button_gen_dpad_r;
}

var button = -4;
if (global.osflavor >= 4)
{
    if (control == "Z") button = global.button0;
    else if (control == "X") button = global.button1;
    else if (control == "C") button = global.button2;
    else if (control == "S") button = global.mod_gp_sprint;
    else if (control == "Q") button = global.mod_gp_quicksave;
}
else
{
    if (control == "Z") button = global.mod_gp_b0;
    else if (control == "X") button = global.mod_gp_b1;
    else if (control == "C") button = global.mod_gp_b2;
    else if (control == "S") button = global.mod_gp_sprint;
    else if (control == "Q") button = global.mod_gp_quicksave;
}

return mod_controls_gp_sprite(button, style, type);
