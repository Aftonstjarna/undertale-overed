// Draws 320x240 Overed Options sub-menu at (argument0, argument1).
// Returns 1 when user backs out, 0 otherwise.
var x0 = argument0;
var y0 = argument1;

if (!variable_global_exists("mod_opt_cursor"))
    global.mod_opt_cursor = 0;

if (keyboard_check_pressed(vk_down))
{
    global.mod_opt_cursor = (global.mod_opt_cursor + 1) % 7;
    snd_play(snd_squeak);
    keyboard_clear(vk_down);
}
if (keyboard_check_pressed(vk_up))
{
    global.mod_opt_cursor = (global.mod_opt_cursor + 6) % 7;
    snd_play(snd_squeak);
    keyboard_clear(vk_up);
}

var toggle_hit = keyboard_check_pressed(vk_left) || keyboard_check_pressed(vk_right) || control_check_pressed(0);
if (toggle_hit)
{
    if (global.mod_opt_cursor == 0)
    {
        global.mod_sprint_enabled = !global.mod_sprint_enabled;
        mod_prompts_save();
        snd_play(snd_select);
    }
    else if (global.mod_opt_cursor == 1)
    {
        global.mod_60fps = !global.mod_60fps;
        if (!global.mod_60fps)
            mod_60fps_reset();
        mod_prompts_save();
        snd_play(snd_select);
    }
    else if (global.mod_opt_cursor == 2)
    {
        global.mod_visible_armor = !global.mod_visible_armor;
        mod_prompts_save();
        snd_play(snd_select);
    }
    else if (global.mod_opt_cursor == 3)
    {
        mod_set_fullscreen(!global.mod_fullscreen);
        snd_play(snd_select);
    }
    else if (global.mod_opt_cursor == 4)
    {
        global.mod_title_overlay = !global.mod_title_overlay;
        mod_prompts_save();
        snd_play(snd_select);
    }
    else if (global.mod_opt_cursor == 5)
    {
        global.mod_bug_fixes = !global.mod_bug_fixes;
        mod_prompts_save();
        snd_play(snd_select);
    }
    else if (control_check_pressed(0))
    {
        snd_play(snd_select);
        control_clear(0);
        return 1;
    }
    keyboard_clear(vk_left);
    keyboard_clear(vk_right);
    control_clear(0);
}

if (control_check_pressed(1))
{
    snd_play(snd_select);
    control_clear(1);
    return 1;
}

draw_set_color(c_white);
ossafe_fill_rectangle(x0 + 8, y0 + 8, x0 + 312, y0 + 232);
draw_set_color(c_black);
ossafe_fill_rectangle(x0 + 11, y0 + 11, x0 + 309, y0 + 229);

scr_setfont(fnt_maintext);
draw_set_color(c_white);
draw_text(x0 + 20, y0 + 16, "OVERED OPTIONS");
draw_set_color(c_ltgray);
scr_drawtext_icons(x0 + 236, y0 + 16, "\*X Back");
draw_set_color(c_white);
ossafe_fill_rectangle(x0 + 11, y0 + 34, x0 + 309, y0 + 35);

var ry = y0 + 46;
var rh = 22;

for (var r = 0; r < 7; r += 1)
{
    var lbl = "";
    var val = "";
    var state = 0;
    if (r == 0) { lbl = "SPRINT"; state = global.mod_sprint_enabled; }
    else if (r == 1) { lbl = "60 FPS"; state = global.mod_60fps; }
    else if (r == 2) { lbl = "VISIBLE ARMOR"; state = global.mod_visible_armor; }
    else if (r == 3) { lbl = "FULLSCREEN"; state = global.mod_fullscreen; }
    else if (r == 4) { lbl = "TITLE HUD"; state = global.mod_title_overlay; }
    else if (r == 5) { lbl = "BUG FIXES"; state = global.mod_bug_fixes; }
    else { lbl = "BACK"; }

    if (global.mod_opt_cursor == r)
    {
        draw_set_color(c_yellow);
        draw_sprite(spr_heartsmall, 0, x0 + 22, ry + (r * rh) + 4);
    }
    else
    {
        draw_set_color(c_white);
    }
    draw_text(x0 + 38, ry + (r * rh), lbl);

    if (r < 6)
    {
        if (state != 0)
            val = "< ON >";
        else
            val = "< OFF >";
        draw_text(x0 + 206, ry + (r * rh), val);
    }
}

draw_set_color(c_ltgray);
scr_drawtext_icons(x0 + 22, y0 + 208, "\*Z Toggle  \*X Back");
draw_set_color(c_white);
return 0;
