// Draws the press-to-map 320x240 Controls menu at (argument0, argument1).
// Returns 1 when the user exits the menu, 0 otherwise.
var ox = argument0;
var oy = argument1;

if (!variable_global_exists("mod_map_cursor"))
{
    global.mod_map_cursor = 0;
    global.mod_map_listening = 0;
    global.mod_map_wait_release = 0;
    global.mod_map_timer = 0;
    global.mod_map_cooldown = 0;
}

if (global.mod_map_cooldown > 0)
{
    global.mod_map_cooldown -= 1;
}

// Main 320x240 panel
draw_set_color(c_white);
ossafe_fill_rectangle(ox + 8, oy + 8, ox + 312, oy + 232);
draw_set_color(c_black);
ossafe_fill_rectangle(ox + 11, oy + 11, ox + 309, oy + 229);

// Header & column captions
scr_setfont(fnt_maintext);
draw_set_color(c_white);
draw_text(ox + 20, oy + 15, "CONTROLS");
draw_set_color(c_ltgray);
draw_text(ox + 150, oy + 15, "KEY");
draw_text(ox + 236, oy + 15, "PAD");

draw_set_color(c_white);
ossafe_fill_rectangle(ox + 11, oy + 35, ox + 309, oy + 36);

// Active controller slot & display style for PAD sprites
var gp_slot = global.mod_gp_slot;
if (gp_slot < 0 && global.osflavor >= 4)
{
    gp_slot = 0;
}
var disp_style = mod_prompts_effective_style();
if (disp_style <= 0)
{
    disp_style = global.mod_auto_style;
    if (disp_style <= 0)
    {
        disp_style = 1;
    }
}

// Draw 7 rows
for (var r = 0; r < 7; r += 1)
{
    var ry = oy + 43 + (r * 21);
    var is_sel = (r == global.mod_map_cursor);

    if (is_sel)
    {
        draw_sprite(spr_heartsmall, 0, ox + 19, ry + 4);
        draw_set_color(c_yellow);
    }
    else
    {
        draw_set_color(c_white);
    }

    if (r == 0)
    {
        draw_text(ox + 34, ry, "CONFIRM");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_b0) + "]");
        var sp0 = mod_controls_gp_sprite(global.mod_gp_b0, disp_style, 0);
        if (sp0 != noone) draw_sprite(sp0, 0, ox + 242, ry + 1);
        else draw_text(ox + 242, ry, "--");
    }
    else if (r == 1)
    {
        draw_text(ox + 34, ry, "CANCEL");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_b1) + "]");
        var sp1 = mod_controls_gp_sprite(global.mod_gp_b1, disp_style, 0);
        if (sp1 != noone) draw_sprite(sp1, 0, ox + 242, ry + 1);
        else draw_text(ox + 242, ry, "--");
    }
    else if (r == 2)
    {
        draw_text(ox + 34, ry, "MENU");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_b2) + "]");
        var sp2 = mod_controls_gp_sprite(global.mod_gp_b2, disp_style, 0);
        if (sp2 != noone) draw_sprite(sp2, 0, ox + 242, ry + 1);
        else draw_text(ox + 242, ry, "--");
    }
    else if (r == 3)
    {
        draw_text(ox + 34, ry, "SPRINT");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_sprint) + "]");
        var sp3 = mod_controls_gp_sprite(global.mod_gp_sprint, disp_style, 0);
        if (sp3 != noone) draw_sprite(sp3, 0, ox + 242, ry + 1);
        else draw_text(ox + 242, ry, "--");
    }
    else if (r == 4)
    {
        draw_text(ox + 34, ry, "QUICKSAVE");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_quicksave) + "]");
        var sp4 = mod_controls_gp_sprite(global.mod_gp_quicksave, disp_style, 0);
        if (sp4 != noone) draw_sprite(sp4, 0, ox + 242, ry + 1);
        else draw_text(ox + 242, ry, "--");
    }
    else if (r == 5)
    {
        draw_text(ox + 34, ry, "RESET DEFAULTS");
    }
    else
    {
        draw_text(ox + 34, ry, "BACK");
    }
}

draw_set_color(c_white);
ossafe_fill_rectangle(ox + 11, oy + 198, ox + 309, oy + 199);
scr_setfont(fnt_small);
draw_set_color(c_ltgray);
scr_drawtext_icons(ox + 20, oy + 207, "\*Z Remap   \*X Back");
scr_setfont(fnt_maintext);
draw_set_color(c_white);

// Listening modal for press-to-map
if (global.mod_map_listening == 1)
{
    var action_name = "CONFIRM";
    if (global.mod_map_cursor == 1) action_name = "CANCEL";
    else if (global.mod_map_cursor == 2) action_name = "MENU";
    else if (global.mod_map_cursor == 3) action_name = "SPRINT";
    else if (global.mod_map_cursor == 4) action_name = "QUICKSAVE";

    draw_set_color(c_white);
    ossafe_fill_rectangle(ox + 38, oy + 76, ox + 282, oy + 164);
    draw_set_color(c_black);
    ossafe_fill_rectangle(ox + 41, oy + 79, ox + 279, oy + 161);

    draw_set_color(c_yellow);
    draw_text(ox + 54, oy + 88, "PRESS KEY OR BUTTON");
    draw_set_color(c_white);
    draw_text(ox + 54, oy + 110, "ACTION: " + action_name);
    scr_setfont(fnt_small);
    draw_set_color(c_ltgray);
    draw_text(ox + 54, oy + 138, "ESC: CANCEL (" + string(max(1, ceil(global.mod_map_timer / 30))) + "s)");
    scr_setfont(fnt_maintext);
    draw_set_color(c_white);

    // Build gamepad button candidate list
    var gp_cands;
    gp_cands[0] = gp_face1;
    gp_cands[1] = gp_face2;
    gp_cands[2] = gp_face3;
    gp_cands[3] = gp_face4;
    gp_cands[4] = gp_shoulderl;
    gp_cands[5] = gp_shoulderlb;
    gp_cands[6] = gp_shoulderr;
    gp_cands[7] = gp_shoulderrb;
    gp_cands[8] = gp_stickl;
    gp_cands[9] = gp_stickr;
    gp_cands[10] = gp_select;
    gp_cands[11] = gp_start;

    if (global.mod_map_wait_release == 1)
    {
        var any_held = keyboard_check(vk_anykey);
        if (!any_held && gp_slot >= 0)
        {
            for (var gi = 0; gi < 12; gi += 1)
            {
                if (mod_controls_gp_check(gp_slot, gp_cands[gi]))
                {
                    any_held = 1;
                    break;
                }
            }
        }
        if (!any_held)
        {
            global.mod_map_wait_release = 0;
        }
        return 0;
    }

    global.mod_map_timer -= 1;
    if (keyboard_check_pressed(vk_escape) || global.mod_map_timer <= 0)
    {
        global.mod_map_listening = 0;
        global.mod_map_cooldown = 8;
        keyboard_clear(vk_escape);
        snd_play(snd_squeak);
        return 0;
    }

    // Check keyboard input
    var picked_kb = -1;
    if (keyboard_check_pressed(vk_shift)) picked_kb = vk_shift;
    else if (keyboard_check_pressed(vk_control)) picked_kb = vk_control;
    else if (keyboard_check_pressed(vk_alt)) picked_kb = vk_alt;
    else if (keyboard_check_pressed(vk_space)) picked_kb = vk_space;
    else if (keyboard_check_pressed(vk_enter)) picked_kb = vk_enter;
    else if (keyboard_check_pressed(vk_tab)) picked_kb = vk_tab;
    else if (keyboard_check_pressed(vk_backspace)) picked_kb = vk_backspace;
    else if (keyboard_check_pressed(vk_insert)) picked_kb = vk_insert;
    else if (keyboard_check_pressed(vk_delete)) picked_kb = vk_delete;
    else if (keyboard_check_pressed(vk_home)) picked_kb = vk_home;
    else if (keyboard_check_pressed(vk_end)) picked_kb = vk_end;
    else if (keyboard_check_pressed(vk_pageup)) picked_kb = vk_pageup;
    else if (keyboard_check_pressed(vk_pagedown)) picked_kb = vk_pagedown;

    if (picked_kb < 0)
    {
        for (var k = 65; k <= 90; k += 1)
        {
            if (keyboard_check_pressed(k)) { picked_kb = k; break; }
        }
    }
    if (picked_kb < 0)
    {
        for (var k2 = 48; k2 <= 57; k2 += 1)
        {
            if (keyboard_check_pressed(k2)) { picked_kb = k2; break; }
        }
    }
    if (picked_kb < 0)
    {
        for (var k3 = 112; k3 <= 123; k3 += 1)
        {
            if (keyboard_check_pressed(k3)) { picked_kb = k3; break; }
        }
    }
    if (picked_kb < 0)
    {
        for (var k4 = 96; k4 <= 105; k4 += 1)
        {
            if (keyboard_check_pressed(k4)) { picked_kb = k4; break; }
        }
    }
    if (picked_kb < 0)
    {
        for (var k5 = 186; k5 <= 192; k5 += 1)
        {
            if (keyboard_check_pressed(k5)) { picked_kb = k5; break; }
        }
    }
    if (picked_kb < 0)
    {
        for (var k6 = 219; k6 <= 222; k6 += 1)
        {
            if (keyboard_check_pressed(k6)) { picked_kb = k6; break; }
        }
    }

    if (picked_kb > 0)
    {
        var old_kb = -1;
        if (global.mod_map_cursor == 0) old_kb = global.mod_kb_b0;
        else if (global.mod_map_cursor == 1) old_kb = global.mod_kb_b1;
        else if (global.mod_map_cursor == 2) old_kb = global.mod_kb_b2;

        if (global.mod_map_cursor == 0)
        {
            if (global.mod_kb_b1 == picked_kb) global.mod_kb_b1 = old_kb;
            if (global.mod_kb_b2 == picked_kb) global.mod_kb_b2 = old_kb;
            global.mod_kb_b0 = picked_kb;
        }
        else if (global.mod_map_cursor == 1)
        {
            if (global.mod_kb_b0 == picked_kb) global.mod_kb_b0 = old_kb;
            if (global.mod_kb_b2 == picked_kb) global.mod_kb_b2 = old_kb;
            global.mod_kb_b1 = picked_kb;
        }
        else if (global.mod_map_cursor == 2)
        {
            if (global.mod_kb_b0 == picked_kb) global.mod_kb_b0 = old_kb;
            if (global.mod_kb_b1 == picked_kb) global.mod_kb_b1 = old_kb;
            global.mod_kb_b2 = picked_kb;
        }
        else if (global.mod_map_cursor == 3)
        {
            global.mod_kb_sprint = picked_kb;
        }
        else if (global.mod_map_cursor == 4)
        {
            global.mod_kb_quicksave = picked_kb;
        }

        mod_prompts_save();
        snd_play(snd_select);
        keyboard_clear(picked_kb);
        control_clear(0);
        control_clear(1);
        global.mod_map_listening = 0;
        global.mod_map_cooldown = 8;
        return 0;
    }

    // Check controller button input
    if (gp_slot >= 0)
    {
        var picked_gp = -1;
        for (var gi2 = 0; gi2 < 12; gi2 += 1)
        {
            if (mod_controls_gp_pressed(gp_slot, gp_cands[gi2]))
            {
                picked_gp = gp_cands[gi2];
                break;
            }
        }

        if (picked_gp >= 0)
        {
            var old_gp = -1;
            if (global.mod_map_cursor == 0) old_gp = global.mod_gp_b0;
            else if (global.mod_map_cursor == 1) old_gp = global.mod_gp_b1;
            else if (global.mod_map_cursor == 2) old_gp = global.mod_gp_b2;

            if (global.mod_map_cursor == 0)
            {
                if (global.mod_gp_b1 == picked_gp) global.mod_gp_b1 = old_gp;
                if (global.mod_gp_b2 == picked_gp) global.mod_gp_b2 = old_gp;
                global.mod_gp_b0 = picked_gp;
            }
            else if (global.mod_map_cursor == 1)
            {
                if (global.mod_gp_b0 == picked_gp) global.mod_gp_b0 = old_gp;
                if (global.mod_gp_b2 == picked_gp) global.mod_gp_b2 = old_gp;
                global.mod_gp_b1 = picked_gp;
            }
            else if (global.mod_map_cursor == 2)
            {
                if (global.mod_gp_b0 == picked_gp) global.mod_gp_b0 = old_gp;
                if (global.mod_gp_b1 == picked_gp) global.mod_gp_b1 = old_gp;
                global.mod_gp_b2 = picked_gp;
            }
            else if (global.mod_map_cursor == 3)
            {
                global.mod_gp_sprint = picked_gp;
            }
            else if (global.mod_map_cursor == 4)
            {
                global.mod_gp_quicksave = picked_gp;
            }

            mod_prompts_save();
            snd_play(snd_select);
            control_clear(0);
            control_clear(1);
            global.mod_map_listening = 0;
            global.mod_map_cooldown = 8;
            return 0;
        }
    }

    return 0;
}

if (global.mod_map_cooldown > 0)
{
    return 0;
}

// Menu navigation (keyboard arrows + gamepad dpad/stick synthesized by obj_time_Step_1)
var nav_down = keyboard_check_pressed(vk_down);
var nav_up = keyboard_check_pressed(vk_up);

if (nav_down)
{
    global.mod_map_cursor = (global.mod_map_cursor + 1) % 7;
    snd_play(snd_squeak);
    keyboard_clear(vk_down);
}
if (nav_up)
{
    global.mod_map_cursor = (global.mod_map_cursor + 6) % 7;
    snd_play(snd_squeak);
    keyboard_clear(vk_up);
}

if (control_check_pressed(0))
{
    if (global.mod_map_cursor <= 4)
    {
        global.mod_map_listening = 1;
        global.mod_map_wait_release = 1;
        global.mod_map_timer = 150;
        snd_play(snd_select);
        control_clear(0);
    }
    else if (global.mod_map_cursor == 5)
    {
        mod_controls_reset_defaults();
        snd_play(snd_save);
        control_clear(0);
    }
    else
    {
        snd_play(snd_select);
        control_clear(0);
        return 1;
    }
}

if (control_check_pressed(1))
{
    snd_play(snd_select);
    control_clear(1);
    return 1;
}

return 0;
