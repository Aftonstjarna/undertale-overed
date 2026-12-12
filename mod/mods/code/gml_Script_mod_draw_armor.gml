// Draws directional overworld armor overlay aligned to Frisk's sprite.
var px = argument0;
var py = argument1;
var is_inwater = argument2;
var draw_col = argument3;
var draw_alpha = argument4;
var draw_idx = argument5;
var is_run_spr = argument6;

if (!variable_global_exists("mod_visible_armor") || !global.mod_visible_armor)
    exit;
if (global.armor == 4 || global.flag[85] == 1)
    exit;

var face = global.facing; // 0=down, 1=right, 2=up, 3=left
var a_xs = 1;
var a_xo = 0;
if (face == 3)
{
    a_xs = -1;
    a_xo = 20;
}

var a_spr = -1;
switch (global.armor)
{
    case 12:
        if (face == 0) a_spr = spr_armor_ribbon_d;
        else if (face == 2) a_spr = spr_armor_ribbon_u;
        else a_spr = spr_armor_ribbon_r;
        break;
    case 15:
        if (face == 0) a_spr = spr_armor_bandanna_d;
        else if (face == 2) a_spr = spr_armor_bandanna_u;
        else a_spr = spr_armor_bandanna_r;
        break;
    case 24:
        if (face == 0) a_spr = spr_armor_tutu_d;
        else if (face == 2) a_spr = spr_armor_tutu_u;
        else a_spr = spr_armor_tutu_r;
        break;
    case 44:
        if (face == 0) a_spr = spr_armor_glasses_d;
        else if (face == 2) a_spr = spr_armor_glasses_u;
        else a_spr = spr_armor_glasses_r;
        break;
    case 46:
        if (face == 0) a_spr = spr_armor_apron_d;
        else if (face == 2) a_spr = spr_armor_apron_u;
        else a_spr = spr_armor_apron_r;
        break;
    case 48:
        if (face == 0) a_spr = spr_armor_cowboy_d;
        else if (face == 2) a_spr = spr_armor_cowboy_u;
        else a_spr = spr_armor_cowboy_r;
        break;
    case 50:
        if (face == 0) a_spr = spr_armor_locket_d;
        else if (face == 2) a_spr = spr_armor_locket_u;
        else a_spr = spr_armor_locket_r;
        break;
    case 53:
        if (face == 0) a_spr = spr_armor_locket_real_d;
        else if (face == 2) a_spr = spr_armor_locket_real_u;
        else a_spr = spr_armor_locket_real_r;
        break;
    case 64:
        if (face == 0) a_spr = spr_armor_temmie_d;
        else if (face == 2) a_spr = spr_armor_temmie_u;
        else a_spr = spr_armor_temmie_r;
        break;
}

if (a_spr < 0)
    exit;

var bob = 0;
if (!is_run_spr && (floor(draw_idx) == 1 || floor(draw_idx) == 3))
    bob = 1;

if (is_inwater)
{
    var part_col = c_white;
    if (room == room_water_waterfall3)
        part_col = c_black;
    draw_sprite_part_ext(a_spr, 0, 0, 0, 20, 25, px + a_xo, py + 5 + bob, a_xs, 1, part_col, draw_alpha);
}
else
{
    draw_sprite_ext(a_spr, 0, px + a_xo, py + bob, a_xs, 1, image_angle, draw_col, draw_alpha);
}
