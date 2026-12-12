// Draws scrollable 320x240 achievements viewer at (argument0, argument1).
// Returns 1 if the user pressed Cancel to exit, 0 otherwise.
var x0 = argument0;
var y0 = argument1;

if (!variable_global_exists("ach_count"))
{
    mod_achievements_init();
}

var visible_rows = 7;

if (keyboard_check_pressed(vk_down))
{
    global.mod_ach_cursor += 1;
    if (global.mod_ach_cursor >= global.ach_count)
    {
        global.mod_ach_cursor = 0;
        global.mod_ach_scroll = 0;
    }
    else if (global.mod_ach_cursor >= global.mod_ach_scroll + visible_rows)
    {
        global.mod_ach_scroll = global.mod_ach_cursor - visible_rows + 1;
    }
    snd_play(snd_squeak);
    keyboard_clear(vk_down);
}
if (keyboard_check_pressed(vk_up))
{
    global.mod_ach_cursor -= 1;
    if (global.mod_ach_cursor < 0)
    {
        global.mod_ach_cursor = global.ach_count - 1;
        global.mod_ach_scroll = max(0, global.ach_count - visible_rows);
    }
    else if (global.mod_ach_cursor < global.mod_ach_scroll)
    {
        global.mod_ach_scroll = global.mod_ach_cursor;
    }
    snd_play(snd_squeak);
    keyboard_clear(vk_up);
}

// Count unlocked
var unlocked_total = 0;
for (var i = 0; i < global.ach_count; i += 1)
{
    if (global.ach_unlocked[i] != 0)
    {
        unlocked_total += 1;
    }
}

// Main outer box
draw_set_color(c_white);
ossafe_fill_rectangle(x0 + 8, y0 + 8, x0 + 312, y0 + 232);
draw_set_color(c_black);
ossafe_fill_rectangle(x0 + 11, y0 + 11, x0 + 309, y0 + 229);

// Header
scr_setfont(fnt_maintext);
draw_set_color(c_white);
draw_text(x0 + 18, y0 + 15, "TROPHIES");

if (unlocked_total >= global.ach_count)
{
    draw_set_color(c_yellow);
}
else
{
    draw_set_color(c_ltgray);
}
draw_text(x0 + 124, y0 + 15, string(unlocked_total) + " / " + string(global.ach_count));

draw_set_color(c_ltgray);
scr_drawtext_icons(x0 + 238, y0 + 15, "\*X Back");

// Divider line
draw_set_color(c_white);
ossafe_fill_rectangle(x0 + 11, y0 + 33, x0 + 309, y0 + 34);

// List rows
for (var r = 0; r < visible_rows; r += 1)
{
    var idx = global.mod_ach_scroll + r;
    if (idx >= global.ach_count)
    {
        break;
    }
    var ry = y0 + 39 + (r * 19);
    var is_sel = (idx == global.mod_ach_cursor);
    var is_unl = (global.ach_unlocked[idx] != 0);

    if (is_sel)
    {
        draw_sprite(spr_heartsmall, 0, x0 + 17, ry + 4);
    }

    var spr = spr_trophy_locked;
    if (is_unl)
    {
        var rk = global.ach_rank[idx];
        if (rk == 0) spr = spr_trophy_bronze;
        else if (rk == 1) spr = spr_trophy_silver;
        else if (rk == 2) spr = spr_trophy_gold;
        else spr = spr_trophy_platinum;
    }
    draw_sprite_ext(spr, 0, x0 + 31, ry + 1, 0.56, 0.56, 0, c_white, 1);

    var rk_col = c_dkgray;
    if (is_unl)
    {
        var rk2 = global.ach_rank[idx];
        if (rk2 == 0) rk_col = make_color_rgb(205, 139, 91);
        else if (rk2 == 1) rk_col = make_color_rgb(200, 200, 232);
        else if (rk2 == 2) rk_col = make_color_rgb(255, 215, 0);
        else rk_col = make_color_rgb(127, 255, 212);
    }
    if (is_sel)
    {
        draw_set_color(c_yellow);
    }
    else if (is_unl)
    {
        draw_set_color(c_white);
    }
    else
    {
        draw_set_color(c_gray);
    }

    var row_name = global.ach_name[idx];
    if (string_length(row_name) > 27)
    {
        row_name = string_copy(row_name, 1, 24) + "...";
    }
    draw_text(x0 + 50, ry, row_name);

    // Small rank pill tag on right
    scr_setfont(fnt_small);
    draw_set_color(rk_col);
    var rtag = "B";
    if (global.ach_rank[idx] == 1) rtag = "S";
    else if (global.ach_rank[idx] == 2) rtag = "G";
    else if (global.ach_rank[idx] == 3) rtag = "P";
    draw_text(x0 + 292, ry + 4, rtag);
    scr_setfont(fnt_maintext);
}

// Scrollbar indicator
if (global.ach_count > visible_rows)
{
    draw_set_color(c_dkgray);
    ossafe_fill_rectangle(x0 + 303, y0 + 40, x0 + 305, y0 + 168);
    var thumb_y = y0 + 40 + round((global.mod_ach_scroll / (global.ach_count - visible_rows)) * 108);
    draw_set_color(c_white);
    ossafe_fill_rectangle(x0 + 303, thumb_y, x0 + 305, thumb_y + 20);
}

// Bottom details divider
draw_set_color(c_white);
ossafe_fill_rectangle(x0 + 11, y0 + 174, x0 + 309, y0 + 175);

var cur = global.mod_ach_cursor;
var cur_unl = (global.ach_unlocked[cur] != 0);
var rk_str = "Bronze";
var rk_c = make_color_rgb(205, 139, 91);
if (global.ach_rank[cur] == 1)
{
    rk_str = "Silver";
    rk_c = make_color_rgb(200, 200, 232);
}
else if (global.ach_rank[cur] == 2)
{
    rk_str = "Gold";
    rk_c = make_color_rgb(255, 215, 0);
}
else if (global.ach_rank[cur] == 3)
{
    rk_str = "Platinum";
    rk_c = make_color_rgb(127, 255, 212);
}

scr_setfont(fnt_small);
draw_set_color(rk_c);
draw_text(x0 + 18, y0 + 180, rk_str);

if (cur_unl)
{
    draw_set_color(c_lime);
    draw_text(x0 + 78, y0 + 180, "[UNLOCKED]");
}
else
{
    draw_set_color(c_gray);
    draw_text(x0 + 78, y0 + 180, "[LOCKED]");
}

scr_setfont(fnt_maintext);
draw_set_color(c_white);
var full_name = global.ach_name[cur];
if (string_length(full_name) > 35)
{
    full_name = string_copy(full_name, 1, 32) + "...";
}
draw_text(x0 + 18, y0 + 190, full_name);

scr_setfont(fnt_small);
draw_set_color(c_ltgray);
draw_text(x0 + 18, y0 + 210, global.ach_desc[cur]);

scr_setfont(fnt_maintext);
draw_set_color(c_white);

if (control_check_pressed(1))
{
    control_clear(1);
    snd_play(snd_select);
    return 1;
}
return 0;
