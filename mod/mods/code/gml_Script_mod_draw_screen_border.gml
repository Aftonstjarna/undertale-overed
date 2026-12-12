// Draws the active console border scaled to (bx, by, bw, bh) with alpha.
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
    if (room_id == room_water_undynefinal3 || room_id == room_fire_elevator || room_id == room_fire_finalelevator || room_id == room_fire_labelevator || room_id == room_truelab_elevatorinside || room_id == room_riverman_transition || room_id == room_dogshrine || room_id == room_dogshrine_ruined || room_id == room_dogshrine_mewmew || room_id == room_dogshrine_xbox)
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

if (border_id == 2)
{
    draw_sprite_stretched_ext(spr_mod_border_sepia, 0, bx, by, bw, bh, c_white, alpha_mult);

    // Draw official animated 1080p Sepia idle / Flowey overlays when extracted
    if (sprite_get_width(spr_mod_border_sepia_1a) > 8)
    {
        if (advance_fade && (!variable_global_exists("mod_60fps_sub") || !global.mod_60fps_sub))
        {
            if (instance_exists(obj_stalkerflowey))
                global.screen_border_state = min(1, global.screen_border_state + (1 / 60));
            else
                global.screen_border_state = max(0, global.screen_border_state - (1 / 60));
        }

        var idle_min = 300000;
        var idle_time = 0;
        if (obj_time.idle && current_time >= (obj_time.idle_time + idle_min))
            idle_time = current_time - (obj_time.idle_time + idle_min);
        var idle_frame = floor(idle_time / 100) % 3;

        var sx = bw / 1920;
        var sy = bh / 1080;
        var ov0 = -1;
        if (idle_frame == 1) ov0 = spr_mod_border_sepia_1a;
        else if (idle_frame == 2) ov0 = spr_mod_border_sepia_1b;

        if (ov0 >= 0)
            draw_sprite_ext(ov0, 0, bx + (34 * sx), by + (679 * sy), sx, sy, 0, c_white, alpha_mult);
        if (global.screen_border_state > 0 && sprite_get_width(spr_mod_border_sepia_glow) > 8)
            draw_sprite_ext(spr_mod_border_sepia_glow, 0, bx + (34 * sx), by + (679 * sy), sx, sy, 0, c_white, alpha_mult * global.screen_border_state * 0.5);

        if (idle_frame == 1)
        {
            draw_sprite_ext(spr_mod_border_sepia_2a, 0, bx + (94 * sx), by + (939 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_3a, 0, bx + (269 * sx), by + (489 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_4a, 0, bx, by + (319 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_5a, 0, bx + (209 * sx), by + (34 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_6a, 0, bx + (1734 * sx), by, sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_7a, 0, bx + (1829 * sx), by + (359 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_8a, 0, bx + (1789 * sx), by + (709 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_9a, 0, bx + (1584 * sx), by + (1049 * sy), sx, sy, 0, c_white, alpha_mult);
        }
        else if (idle_frame == 2)
        {
            draw_sprite_ext(spr_mod_border_sepia_2b, 0, bx + (94 * sx), by + (939 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_3b, 0, bx + (269 * sx), by + (489 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_4b, 0, bx, by + (319 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_5b, 0, bx + (209 * sx), by + (34 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_6b, 0, bx + (1734 * sx), by, sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_7b, 0, bx + (1829 * sx), by + (359 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_8b, 0, bx + (1789 * sx), by + (709 * sy), sx, sy, 0, c_white, alpha_mult);
            draw_sprite_ext(spr_mod_border_sepia_9b, 0, bx + (1584 * sx), by + (1049 * sy), sx, sy, 0, c_white, alpha_mult);
        }
    }
    exit;
}

var spr = -1;
if (border_id == 1) spr = spr_mod_border_line;
else if (border_id == 4) spr = spr_mod_border_ruins;
else if (border_id == 5) spr = spr_mod_border_tundra;
else if (border_id == 6) spr = spr_mod_border_water;
else if (border_id == 7) spr = spr_mod_border_fire;
else if (border_id == 8) spr = spr_mod_border_castle;
else if (border_id == 9) spr = spr_mod_border_truelab;
else if (border_id == 10) spr = spr_mod_border_rad;
else if (border_id == 11 && sprite_get_width(spr_mod_border_anime) >= 960) spr = spr_mod_border_anime;
else if (border_id == 12 && sprite_get_width(spr_mod_border_dog) >= 960) spr = spr_mod_border_dog;
else if (border_id == 13 && sprite_get_width(spr_mod_border_xbox) >= 960) spr = spr_mod_border_xbox;

if (spr >= 0)
{
    draw_sprite_stretched_ext(spr, 0, bx, by, bw, bh, c_white, alpha_mult);
}
