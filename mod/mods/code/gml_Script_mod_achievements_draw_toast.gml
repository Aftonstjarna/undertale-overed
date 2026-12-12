if (!variable_global_exists("ach_count"))
{
    exit;
}

var gw = display_get_gui_width();
var sc = max(1, gw / 640);

// Dequeue next trophy toast if idle
if (global.ach_toast_active < 0 && global.ach_q_head != global.ach_q_tail)
{
    global.ach_toast_active = global.ach_q[global.ach_q_head];
    global.ach_q_head = (global.ach_q_head + 1) % 64;
    global.ach_toast_timer = 0;
    snd_play(snd_bell);
}

draw_set_halign(fa_left);
draw_set_valign(fa_top);

if (global.ach_toast_active >= 0)
{
    var t = global.ach_toast_timer;
    var slide = 1;
    if (t < 12)
    {
        slide = t / 12;
    }
    else if (t > 132)
    {
        slide = max(0, (150 - t) / 18);
    }

    var box_w = round(256 * sc);
    var box_h = round(44 * sc);
    var margin = round(10 * sc);
    var bx1 = gw - margin - round(box_w * slide);
    var by1 = margin;
    var bx2 = bx1 + box_w;
    var by2 = by1 + box_h;

    draw_set_color(c_white);
    ossafe_fill_rectangle(bx1, by1, bx2, by2);
    draw_set_color(c_black);
    ossafe_fill_rectangle(bx1 + round(3 * sc), by1 + round(3 * sc), bx2 - round(3 * sc), by2 - round(3 * sc));

    var idx = global.ach_toast_active;
    var rk = global.ach_rank[idx];
    var spr = spr_trophy_bronze;
    var rk_label = "BRONZE TROPHY";
    var rk_col = make_color_rgb(205, 139, 91);
    if (rk == 1)
    {
        spr = spr_trophy_silver;
        rk_label = "SILVER TROPHY";
        rk_col = make_color_rgb(200, 200, 232);
    }
    else if (rk == 2)
    {
        spr = spr_trophy_gold;
        rk_label = "GOLD TROPHY";
        rk_col = make_color_rgb(255, 215, 0);
    }
    else if (rk == 3)
    {
        spr = spr_trophy_platinum;
        rk_label = "PLATINUM TROPHY";
        rk_col = make_color_rgb(127, 255, 212);
    }

    var icon_sc = 1.2 * sc;
    draw_sprite_ext(spr, 0, bx1 + round(8 * sc), by1 + round(7 * sc), icon_sc, icon_sc, 0, c_white, 1);

    var tx = bx1 + round(44 * sc);
    scr_setfont(fnt_small);
    draw_set_color(rk_col);
    draw_text_transformed(tx, by1 + round(7 * sc), rk_label, sc, sc, 0);

    scr_setfont(fnt_maintext);
    draw_set_color(c_white);
    var title = global.ach_name[idx];
    if (string_length(title) > 28)
    {
        title = string_copy(title, 1, 25) + "...";
    }
    draw_text_transformed(tx, by1 + round(17 * sc), title, sc, sc, 0);

    if (!variable_global_exists("mod_60fps_sub") || !global.mod_60fps_sub)
    {
        global.ach_toast_timer += 1;
        if (global.ach_toast_timer >= 150)
        {
            global.ach_toast_active = -1;
            global.ach_toast_timer = 0;
        }
    }
}

// Quicksave F5 confirmation toast
if (variable_global_exists("mod_quicksave_toast_timer") && global.mod_quicksave_toast_timer > 0)
{
    var y_off = round(10 * sc);
    if (global.ach_toast_active >= 0)
    {
        y_off += round(50 * sc);
    }
    var sw = round(128 * sc);
    var sh = round(26 * sc);
    var sx1 = gw - round(10 * sc) - sw;
    var sy1 = y_off;
    draw_set_color(c_white);
    ossafe_fill_rectangle(sx1, sy1, sx1 + sw, sy1 + sh);
    draw_set_color(c_black);
    ossafe_fill_rectangle(sx1 + round(2 * sc), sy1 + round(2 * sc), sx1 + sw - round(2 * sc), sy1 + sh - round(2 * sc));
    scr_setfont(fnt_maintext);
    draw_set_color(c_yellow);
    draw_text_transformed(sx1 + round(12 * sc), sy1 + round(5 * sc), "FILE SAVED.", sc, sc, 0);
}

draw_set_color(c_white);
