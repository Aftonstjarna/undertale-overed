if (confirmed == 1)
    exit;

var gw = display_get_gui_width();
var gh = display_get_gui_height();
var sc = max(1, min(gw / 640, gh / 480));

var bw = round(380 * sc);
var bh = round(166 * sc);
var bx1 = floor((gw - bw) / 2);
var by1 = floor((gh - bh) / 2);
var bx2 = bx1 + bw;
var by2 = by1 + bh;

draw_set_halign(fa_left);
draw_set_valign(fa_top);
draw_set_color(c_white);
ossafe_fill_rectangle(bx1, by1, bx2, by2);
draw_set_color(c_black);
ossafe_fill_rectangle(bx1 + round(3 * sc), by1 + round(3 * sc), bx2 - round(3 * sc), by2 - round(3 * sc));

scr_setfont(fnt_maintext);
draw_set_color(c_white);
draw_text_transformed(bx1 + round(18 * sc), by1 + round(14 * sc), "* Which shrine under the sink?", sc, sc, 0);

var labels;
labels[0] = "DOG SHRINE (PS4)";
labels[1] = "RUINED SHRINE / MEW MEW (SWITCH)";
labels[2] = "DOG CASINO (XBOX)";
labels[3] = "DO NOT ENTER";

var ry = by1 + round(48 * sc);
var rh = round(26 * sc);
for (var i = 0; i < 4; i += 1)
{
    var iy = ry + (i * rh);
    if (cursor == i)
    {
        draw_set_color(c_yellow);
        draw_sprite_ext(spr_heartsmall, 0, bx1 + round(22 * sc), iy + round(5 * sc), sc, sc, 0, c_white, 1);
    }
    else
    {
        draw_set_color(c_white);
    }
    draw_text_transformed(bx1 + round(44 * sc), iy, labels[i], sc, sc, 0);
}
draw_set_color(c_white);
