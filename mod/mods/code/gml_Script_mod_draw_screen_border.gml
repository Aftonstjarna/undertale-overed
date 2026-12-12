// Draws the active 960x540 console border scaled to (bx, by, bw, bh) with alpha.
var border_id = argument0;
var bx = argument1;
var by = argument2;
var bw = argument3;
var bh = argument4;
var alpha_mult = argument5;
var advance_fade = argument6;

if (border_id == 3)
{
    var room_id = global.currentroom;
    if ((room_id >= room_area1 && room_id <= room_ruinsexit) || (room >= room_introstory && room <= room_intromenu) || (room >= room_settings && room <= room_controltest))
        border_id = 4;
    if ((room_id >= room_tundra1 && room_id <= room_fogroom) || room_id == room_shop1 || (room_id >= room_icecave1 && room_id <= room_ice_dog))
        border_id = 5;
    if ((room_id >= room_water1 && room_id <= room_water_undynefinal3) || room_id == room_shop2 || room_id == room_shop5)
        border_id = 6;
    if ((room_id >= room_fire1 && room_id <= room_fire_finalelevator) || room_id == room_shop3 || room_id == room_shop4 || (room_id >= room_fire_labelevator && room_id <= room_truelab_elevatorinside))
        border_id = 7;
    if (room_id >= room_castle_elevatorout && room_id <= room_castle_trueexit)
        border_id = 8;
    if (room_id >= room_truelab_elevator && room_id <= room_truelab_power)
        border_id = 9;
    if (room_id == room_water_undynefinal3 || room_id == room_fire_elevator || room_id == room_fire_finalelevator || room_id == room_fire_labelevator || room_id == room_truelab_elevatorinside || room_id == room_riverman_transition || room_id == room_dogshrine)
        border_id = 3.5;
    if (global.flag[479] == 0 && (room_id == room_truelab_elevator || room_id == room_truelab_hall1))
        border_id = 3.5;

    if (border_id != global.screen_border_state)
    {
        if (global.screen_border_state != 0)
        {
            if (global.screen_border_dynamic_fade_id == border_id)
                global.screen_border_dynamic_fade_level = 1 - global.screen_border_dynamic_fade_level;
            else
                global.screen_border_dynamic_fade_level = 1;
            global.screen_border_dynamic_fade_id = global.screen_border_state;
        }
        global.screen_border_state = border_id;
    }

    if (global.screen_border_dynamic_fade_level > 0)
    {
        if (advance_fade && (!variable_global_exists("mod_60fps_sub") || !global.mod_60fps_sub))
            global.screen_border_dynamic_fade_level -= (1 / 30);

        if (global.screen_border_dynamic_fade_level > 0)
        {
            mod_draw_screen_border(global.screen_border_dynamic_fade_id, bx, by, bw, bh, alpha_mult, false);
            alpha_mult *= (1 - global.screen_border_dynamic_fade_level);
        }
        else
        {
            global.screen_border_dynamic_fade_id = 0;
            global.screen_border_dynamic_fade_level = 0;
        }
    }
}

if (border_id == 3.5 || border_id == 0)
{
    exit;
}

var spr = -1;
if (border_id == 1) spr = spr_mod_border_line;
else if (border_id == 2) spr = spr_mod_border_sepia;
else if (border_id == 4) spr = spr_mod_border_ruins;
else if (border_id == 5) spr = spr_mod_border_tundra;
else if (border_id == 6) spr = spr_mod_border_water;
else if (border_id == 7) spr = spr_mod_border_fire;
else if (border_id == 8) spr = spr_mod_border_castle;
else if (border_id == 9) spr = spr_mod_border_truelab;
else if (border_id == 10) spr = spr_mod_border_rad;

if (spr >= 0)
{
    draw_sprite_stretched_ext(spr, 0, bx, by, bw, bh, c_white, alpha_mult);
}
