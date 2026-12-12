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
    if (control == "X") button = global.button1;
    if (control == "C") button = global.button2;
}
else
{
    if (control == "Z") button = global.mod_gp_b0;
    if (control == "X") button = global.mod_gp_b1;
    if (control == "C") button = global.mod_gp_b2;
}

if (style == 1)
{
    if (button == gp_face1) { if (type == 1) return buttonL_xbox_a; return button_xbox_a; }
    if (button == gp_face2) { if (type == 1) return buttonL_xbox_b; return button_xbox_b; }
    if (button == gp_face3) { if (type == 1) return buttonL_xbox_x; return button_xbox_x; }
    if (button == gp_face4) { if (type == 1) return buttonL_xbox_y; return button_xbox_y; }
    if (button == gp_shoulderl) { if (type == 1) return buttonL_xbox_lb; return button_xbox_lb; }
    if (button == gp_shoulderlb) { if (type == 1) return buttonL_xbox_lt; return button_xbox_lt; }
    if (button == gp_shoulderr) { if (type == 1) return buttonL_xbox_rb; return button_xbox_rb; }
    if (button == gp_shoulderrb) { if (type == 1) return buttonL_xbox_rt; return button_xbox_rt; }
    if (button == gp_stickl) { if (type == 1) return buttonL_xbox_ls; return button_xbox_ls; }
    if (button == gp_stickr) { if (type == 1) return buttonL_xbox_rs; return button_xbox_rs; }
    if (button == gp_select) { if (type == 1) return buttonL_xbox_view; return button_xbox_view; }
    if (button == gp_start) { if (type == 1) return buttonL_xbox_menu; return button_xbox_menu; }
}
else if (style == 2)
{
    if (os_type == os_psvita)
    {
        if (button == gp_face1) { if (type == 1) return buttonL_vita_cross; return button_vita_cross; }
        if (button == gp_face2) { if (type == 1) return buttonL_vita_circle; return button_vita_circle; }
        if (button == gp_face3) { if (type == 1) return buttonL_vita_square; return button_vita_square; }
        if (button == gp_face4) { if (type == 1) return buttonL_vita_triangle; return button_vita_triangle; }
        if (button == gp_shoulderl) { if (type == 1) return buttonL_vita_l; return button_vita_l; }
        if (button == gp_shoulderr) { if (type == 1) return buttonL_vita_r; return button_vita_r; }
        if (button == gp_select) { if (type == 1) return buttonL_vita_select; return button_vita_select; }
        if (button == gp_start) { if (type == 1) return buttonL_vita_start; return button_vita_start; }
    }
    if (button == gp_face1) { if (type == 1) return buttonL_ps4_cross; return button_ps4_cross; }
    if (button == gp_face2) { if (type == 1) return buttonL_ps4_circle; return button_ps4_circle; }
    if (button == gp_face3) { if (type == 1) return buttonL_ps4_square; return button_ps4_square; }
    if (button == gp_face4) { if (type == 1) return buttonL_ps4_triangle; return button_ps4_triangle; }
    if (button == gp_shoulderl) { if (type == 1) return buttonL_ps4_l1; return button_ps4_l1; }
    if (button == gp_shoulderlb) { if (type == 1) return buttonL_ps4_l2; return button_ps4_l2; }
    if (button == gp_shoulderr) { if (type == 1) return buttonL_ps4_r1; return button_ps4_r1; }
    if (button == gp_shoulderrb) { if (type == 1) return buttonL_ps4_r2; return button_ps4_r2; }
    if (button == gp_stickl) { if (type == 1) return buttonL_ps4_l3; return button_ps4_l3; }
    if (button == gp_stickr) { if (type == 1) return buttonL_ps4_r3; return button_ps4_r3; }
    if (button == gp_select) { if (type == 1) return buttonL_ps4_touchpad; return button_ps4_touchpad; }
    if (button == gp_start) { if (type == 1) return buttonL_ps4_options; return button_ps4_options; }
}
else if (style == 3)
{
    // Nintendo layout: South=B, East=A, West=Y, North=X
    if (button == gp_face1) { if (type == 1) return buttonL_nsw_b; return button_nsw_b; }
    if (button == gp_face2) { if (type == 1) return buttonL_nsw_a; return button_nsw_a; }
    if (button == gp_face3) { if (type == 1) return buttonL_nsw_y; return button_nsw_y; }
    if (button == gp_face4) { if (type == 1) return buttonL_nsw_x; return button_nsw_x; }
    if (button == gp_shoulderl) { if (type == 1) return buttonL_nsw_l; return button_nsw_l; }
    if (button == gp_shoulderlb) { if (type == 1) return buttonL_nsw_zl; return button_nsw_zl; }
    if (button == gp_shoulderr) { if (type == 1) return buttonL_nsw_r; return button_nsw_r; }
    if (button == gp_shoulderrb) { if (type == 1) return buttonL_nsw_zr; return button_nsw_zr; }
    if (button == gp_stickl) { if (type == 1) return buttonL_nsw_ls; return button_nsw_ls; }
    if (button == gp_stickr) { if (type == 1) return buttonL_nsw_rs; return button_nsw_rs; }
    if (button == gp_select) { if (type == 1) return buttonL_nsw_minus; return button_nsw_minus; }
    if (button == gp_start) { if (type == 1) return buttonL_nsw_plus; return button_nsw_plus; }
}
else if (style == 4)
{
    if (button == gp_face1) { if (type == 1) return buttonL_deck_a; return button_deck_a; }
    if (button == gp_face2) { if (type == 1) return buttonL_deck_b; return button_deck_b; }
    if (button == gp_face3) { if (type == 1) return buttonL_deck_x; return button_deck_x; }
    if (button == gp_face4) { if (type == 1) return buttonL_deck_y; return button_deck_y; }
    if (button == gp_shoulderl) { if (type == 1) return buttonL_deck_l1; return button_deck_l1; }
    if (button == gp_shoulderlb) { if (type == 1) return buttonL_deck_l2; return button_deck_l2; }
    if (button == gp_shoulderr) { if (type == 1) return buttonL_deck_r1; return button_deck_r1; }
    if (button == gp_shoulderrb) { if (type == 1) return buttonL_deck_r2; return button_deck_r2; }
    if (button == gp_stickl) { if (type == 1) return buttonL_deck_l3; return button_deck_l3; }
    if (button == gp_stickr) { if (type == 1) return buttonL_deck_r3; return button_deck_r3; }
    if (button == gp_select) { if (type == 1) return buttonL_deck_view; return button_deck_view; }
    if (button == gp_start) { if (type == 1) return buttonL_deck_menu; return button_deck_menu; }
}
else
{
    if (button == gp_face1) { if (type == 1) return buttonL_gen_south; return button_gen_south; }
    if (button == gp_face2) { if (type == 1) return buttonL_gen_east; return button_gen_east; }
    if (button == gp_face3) { if (type == 1) return buttonL_gen_west; return button_gen_west; }
    if (button == gp_face4) { if (type == 1) return buttonL_gen_north; return button_gen_north; }
    if (button == gp_shoulderl) { if (type == 1) return buttonL_gen_l1; return button_gen_l1; }
    if (button == gp_shoulderlb) { if (type == 1) return buttonL_gen_l2; return button_gen_l2; }
    if (button == gp_shoulderr) { if (type == 1) return buttonL_gen_r1; return button_gen_r1; }
    if (button == gp_shoulderrb) { if (type == 1) return buttonL_gen_r2; return button_gen_r2; }
    if (button == gp_stickl) { if (type == 1) return buttonL_gen_l3; return button_gen_l3; }
    if (button == gp_stickr) { if (type == 1) return buttonL_gen_r3; return button_gen_r3; }
    if (button == gp_select) { if (type == 1) return buttonL_gen_select; return button_gen_select; }
    if (button == gp_start) { if (type == 1) return buttonL_gen_start; return button_gen_start; }
}

return noone;
