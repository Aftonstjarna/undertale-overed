if (!variable_global_exists("mod_title_overlay") || !global.mod_title_overlay)
{
    exit;
}
if (instance_exists(obj_time) && obj_time.quit > 0)
{
    exit;
}

var cap = window_get_caption();
if (string_replace_all(cap, " ", "") == "")
{
    exit;
}

var gw = display_get_gui_width();
var sc = max(1, gw / 640);

draw_set_halign(fa_left);
draw_set_valign(fa_top);
scr_setfont(fnt_maintext);

var tw = round(string_width(cap) * sc);
var th = max(round(14 * sc), round(string_height(cap) * sc));
var pad_x = round(5 * sc);
var pad_y = round(2 * sc);
var bx1 = round(8 * sc);
var by1 = round(6 * sc);
var bx2 = bx1 + tw + (pad_x * 2);
var by2 = by1 + th + (pad_y * 2);

var is_special = (cap != "UNDERTALE");

draw_set_color(c_black);
if (is_special)
    draw_set_alpha(0.78);
else
    draw_set_alpha(0.55);
ossafe_fill_rectangle(bx1, by1, bx2, by2);

if (is_special)
{
    draw_set_color(c_white);
    draw_set_alpha(1);
}
else
{
    draw_set_color(c_ltgray);
    draw_set_alpha(0.85);
}
draw_text_transformed(bx1 + pad_x, by1 + pad_y, cap, sc, sc, 0);

draw_set_alpha(1);
draw_set_color(c_white);