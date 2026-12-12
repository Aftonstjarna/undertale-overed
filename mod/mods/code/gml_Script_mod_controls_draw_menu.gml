// Draws the scrollable press-to-map 320x240 Controls menu at (argument0, argument1).
// Returns 1 when the user exits the menu, 0 otherwise.
var ox = argument0;
var oy = argument1;

if (!variable_global_exists("mod_map_cursor"))
{
    global.mod_map_cursor = 0;
    global.mod_map_scroll = 0;
    global.mod_map_listening = 0;
    global.mod_map_wait_release = 0;
    global.mod_map_timer = 0;
    global.mod_map_cooldown = 0;
}
if (!variable_global_exists("mod_map_scroll"))
{
    global.mod_map_scroll = 0;
}

var is_main_step = (!variable_global_exists("mod_60fps_sub") || !global.mod_60fps_sub);
if (is_main_step && global.mod_map_cooldown > 0)
{
    global.mod_map_cooldown -= 1;
}

var row_count = 11;
var visible_rows = 7;
var max_scroll = row_count - visible_rows;
global.mod_map_scroll = clamp(global.mod_map_scroll, 0, max_scroll);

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
var use_legacy = (gp_slot < 0 && global.osflavor < 4 && obj_time.j_ch > 0);
var disp_style = mod_prompts_effective_style();
if (disp_style <= 0)
{
    disp_style = global.mod_auto_style;
    if (disp_style <= 0)
    {
        disp_style = 1;
    }
}

// Draw 7 visible rows
for (var vr = 0; vr < visible_rows; vr += 1)
{
    var r = global.mod_map_scroll + vr;
    if (r >= row_count)
    {
        break;
    }
    var ry = oy + 43 + (vr * 21);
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
        if (use_legacy) draw_text(ox + 236, ry, "BTN " + string(global.button0));
        else
        {
            var gp0 = global.mod_gp_b0;
            if (global.osflavor >= 4) gp0 = global.button0;
            var sp0 = mod_controls_gp_sprite(gp0, disp_style, 0);
            if (sp0 != noone) draw_sprite(sp0, 0, ox + 242, ry + 1);
            else draw_text(ox + 242, ry, "--");
        }
    }
    else if (r == 1)
    {
        draw_text(ox + 34, ry, "CANCEL");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_b1) + "]");
        if (use_legacy) draw_text(ox + 236, ry, "BTN " + string(global.button1));
        else
        {
            var gp1 = global.mod_gp_b1;
            if (global.osflavor >= 4) gp1 = global.button1;
            var sp1 = mod_controls_gp_sprite(gp1, disp_style, 0);
            if (sp1 != noone) draw_sprite(sp1, 0, ox + 242, ry + 1);
            else draw_text(ox + 242, ry, "--");
        }
    }
    else if (r == 2)
    {
        draw_text(ox + 34, ry, "MENU");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_b2) + "]");
        if (use_legacy) draw_text(ox + 236, ry, "BTN " + string(global.button2));
        else
        {
            var gp2 = global.mod_gp_b2;
            if (global.osflavor >= 4) gp2 = global.button2;
            var sp2 = mod_controls_gp_sprite(gp2, disp_style, 0);
            if (sp2 != noone) draw_sprite(sp2, 0, ox + 242, ry + 1);
            else draw_text(ox + 242, ry, "--");
        }
    }
    else if (r == 3)
    {
        draw_text(ox + 34, ry, "SPRINT");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_sprint) + "]");
        if (use_legacy)
        {
            var lsp = global.mod_leg_sprint;
            if (lsp <= 0) lsp = global.button1;
            draw_text(ox + 236, ry, "BTN " + string(lsp));
        }
        else
        {
            var sp3 = mod_controls_gp_sprite(global.mod_gp_sprint, disp_style, 0);
            if (sp3 != noone) draw_sprite(sp3, 0, ox + 242, ry + 1);
            else draw_text(ox + 242, ry, "--");
        }
    }
    else if (r == 4)
    {
        draw_text(ox + 34, ry, "QUICKSAVE");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_quicksave) + "]");
        if (use_legacy)
        {
            if (global.mod_leg_quicksave > 0) draw_text(ox + 236, ry, "BTN " + string(global.mod_leg_quicksave));
            else draw_text(ox + 242, ry, "--");
        }
        else
        {
            var sp4 = mod_controls_gp_sprite(global.mod_gp_quicksave, disp_style, 0);
            if (sp4 != noone) draw_sprite(sp4, 0, ox + 242, ry + 1);
            else draw_text(ox + 242, ry, "--");
        }
    }
    else if (r == 5)
    {
        draw_text(ox + 34, ry, "MOVE UP");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_up) + "]");
        draw_set_color(c_ltgray);
        draw_text(ox + 236, ry, "D-PAD");
    }
    else if (r == 6)
    {
        draw_text(ox + 34, ry, "MOVE DOWN");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_down) + "]");
        draw_set_color(c_ltgray);
        draw_text(ox + 236, ry, "D-PAD");
    }
    else if (r == 7)
    {
        draw_text(ox + 34, ry, "MOVE LEFT");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_left) + "]");
        draw_set_color(c_ltgray);
        draw_text(ox + 236, ry, "D-PAD");
    }
    else if (r == 8)
    {
        draw_text(ox + 34, ry, "MOVE RIGHT");
        draw_text(ox + 150, ry, "[" + mod_controls_key_name(global.mod_kb_right) + "]");
        draw_set_color(c_ltgray);
        draw_text(ox + 236, ry, "D-PAD");
    }
    else if (r == 9)
    {
        draw_text(ox + 34, ry, "RESET DEFAULTS");
    }
    else
    {
        draw_text(ox + 34, ry, "BACK");
    }
}

// Slim scrollbar on right edge
var sb_top = oy + 42;
var sb_bot = oy + 190;
var sb_h = sb_bot - sb_top;
draw_set_color(c_dkgray);
ossafe_fill_rectangle(ox + 303, sb_top, ox + 306, sb_bot);
var thumb_h = max(18, floor((sb_h * visible_rows) / row_count));
var thumb_y = sb_top + floor(((sb_h - thumb_h) * global.mod_map_scroll) / max_scroll);
draw_set_color(c_white);
ossafe_fill_rectangle(ox + 303, thumb_y, ox + 306, thumb_y + thumb_h);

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
    else if (global.mod_map_cursor == 5) action_name = "MOVE UP";
    else if (global.mod_map_cursor == 6) action_name = "MOVE DOWN";
    else if (global.mod_map_cursor == 7) action_name = "MOVE LEFT";
    else if (global.mod_map_cursor == 8) action_name = "MOVE RIGHT";

    var is_move_row = (global.mod_map_cursor >= 5 && global.mod_map_cursor <= 8);

    draw_set_color(c_white);
    ossafe_fill_rectangle(ox + 38, oy + 76, ox + 282, oy + 164);
    draw_set_color(c_black);
    ossafe_fill_rectangle(ox + 41, oy + 79, ox + 279, oy + 161);

    draw_set_color(c_yellow);
    if (is_move_row) draw_text(ox + 54, oy + 88, "PRESS MOVEMENT KEY");
    else draw_text(ox + 54, oy + 88, "PRESS KEY OR BUTTON");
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

    // Build keyboard candidate list
    var kb_cands;
    var kb_cnt = 0;
    kb_cands[kb_cnt] = vk_shift; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_control; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_alt; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_space; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_enter; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_tab; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_backspace; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_insert; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_delete; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_home; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_end; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_pageup; kb_cnt += 1;
    kb_cands[kb_cnt] = vk_pagedown; kb_cnt += 1;
    for (var k = 65; k <= 90; k += 1) { kb_cands[kb_cnt] = k; kb_cnt += 1; }
    for (var k2 = 48; k2 <= 57; k2 += 1) { kb_cands[kb_cnt] = k2; kb_cnt += 1; }
    for (var k3 = 112; k3 <= 123; k3 += 1) { kb_cands[kb_cnt] = k3; kb_cnt += 1; }
    for (var k4 = 96; k4 <= 105; k4 += 1) { kb_cands[kb_cnt] = k4; kb_cnt += 1; }
    for (var k5 = 186; k5 <= 192; k5 += 1) { kb_cands[kb_cnt] = k5; kb_cnt += 1; }
    for (var k6 = 219; k6 <= 222; k6 += 1) { kb_cands[kb_cnt] = k6; kb_cnt += 1; }
    if (is_move_row)
    {
        kb_cands[kb_cnt] = vk_up; kb_cnt += 1;
        kb_cands[kb_cnt] = vk_down; kb_cnt += 1;
        kb_cands[kb_cnt] = vk_left; kb_cnt += 1;
        kb_cands[kb_cnt] = vk_right; kb_cnt += 1;
    }

    var gp_max = gamepad_get_device_count();
    if (gp_max > 12) gp_max = 12;
    var leg_cnt = 0;
    if (obj_time.j_ch > 0)
    {
        leg_cnt = joystick_buttons(obj_time.j_ch);
        if (leg_cnt > 32) leg_cnt = 32;
    }

    // One-shot baseline snapshot on first frame after entering listening
    if (global.mod_map_wait_release == 1)
    {
        for (var ki = 0; ki < kb_cnt; ki += 1)
        {
            global.mod_map_kb_prev[ki] = keyboard_check(kb_cands[ki]);
        }
        for (var si = 0; si < 12; si += 1)
        {
            var si_conn = (si < gp_max && gamepad_is_connected(si) && !mod_controls_gp_is_ignored(si));
            for (var gi = 0; gi < 12; gi += 1)
            {
                if (si_conn) global.mod_map_gp_prev[(si * 12) + gi] = mod_controls_gp_check(si, gp_cands[gi]);
                else global.mod_map_gp_prev[(si * 12) + gi] = 0;
            }
        }
        for (var li = 1; li <= 32; li += 1)
        {
            if (obj_time.j_ch > 0 && li <= leg_cnt) global.mod_map_leg_prev[li] = joystick_check_button(obj_time.j_ch, li);
            else global.mod_map_leg_prev[li] = 0;
        }
        global.mod_map_wait_release = 0;
        return 0;
    }

    if (is_main_step)
    {
        global.mod_map_timer -= 1;
    }
    if (keyboard_check_pressed(vk_escape) || global.mod_map_timer <= 0)
    {
        global.mod_map_listening = 0;
        global.mod_map_cooldown = 8;
        keyboard_clear(vk_escape);
        snd_play(snd_squeak);
        return 0;
    }

    // Check keyboard rising edges
    var picked_kb = -1;
    for (var ki2 = 0; ki2 < kb_cnt; ki2 += 1)
    {
        var kcode = kb_cands[ki2];
        var cur_k = keyboard_check(kcode);
        var synth_arrow = ((kcode == vk_up && obj_time.j_fu)
            || (kcode == vk_down && obj_time.j_fd)
            || (kcode == vk_left && obj_time.j_fl)
            || (kcode == vk_right && obj_time.j_fr));
        if (!synth_arrow && picked_kb < 0 && (cur_k || keyboard_check_pressed(kcode)) && !global.mod_map_kb_prev[ki2])
        {
            picked_kb = kcode;
        }
        global.mod_map_kb_prev[ki2] = cur_k;
    }

    if (picked_kb > 0)
    {
        var row = global.mod_map_cursor;
        var old_kb = -1;
        if (row == 0) old_kb = global.mod_kb_b0;
        else if (row == 1) old_kb = global.mod_kb_b1;
        else if (row == 2) old_kb = global.mod_kb_b2;
        else if (row == 5) old_kb = global.mod_kb_up;
        else if (row == 6) old_kb = global.mod_kb_down;
        else if (row == 7) old_kb = global.mod_kb_left;
        else if (row == 8) old_kb = global.mod_kb_right;

        if (row <= 2 || row >= 5)
        {
            if (row != 0 && global.mod_kb_b0 == picked_kb) global.mod_kb_b0 = old_kb;
            if (row != 1 && global.mod_kb_b1 == picked_kb) global.mod_kb_b1 = old_kb;
            if (row != 2 && global.mod_kb_b2 == picked_kb) global.mod_kb_b2 = old_kb;
            if (row != 5 && global.mod_kb_up == picked_kb) global.mod_kb_up = old_kb;
            if (row != 6 && global.mod_kb_down == picked_kb) global.mod_kb_down = old_kb;
            if (row != 7 && global.mod_kb_left == picked_kb) global.mod_kb_left = old_kb;
            if (row != 8 && global.mod_kb_right == picked_kb) global.mod_kb_right = old_kb;

            if (row == 0) global.mod_kb_b0 = picked_kb;
            else if (row == 1) global.mod_kb_b1 = picked_kb;
            else if (row == 2) global.mod_kb_b2 = picked_kb;
            else if (row == 5) global.mod_kb_up = picked_kb;
            else if (row == 6) global.mod_kb_down = picked_kb;
            else if (row == 7) global.mod_kb_left = picked_kb;
            else if (row == 8) global.mod_kb_right = picked_kb;
        }
        else if (row == 3)
        {
            global.mod_kb_sprint = picked_kb;
        }
        else if (row == 4)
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

    // Scan all connected modern gamepad slots (XInput 0..3 + DirectInput 4..11) for rising edges
    var any_modern_gp = 0;
    var picked_gp = -1;
    var picked_slot = -1;
    for (var si2 = 0; si2 < gp_max; si2 += 1)
    {
        if (gamepad_is_connected(si2) && !mod_controls_gp_is_ignored(si2))
        {
            any_modern_gp = 1;
            for (var gi2 = 0; gi2 < 12; gi2 += 1)
            {
                var cur_g = mod_controls_gp_check(si2, gp_cands[gi2]);
                if (picked_gp < 0 && cur_g && !global.mod_map_gp_prev[(si2 * 12) + gi2])
                {
                    picked_gp = gp_cands[gi2];
                    picked_slot = si2;
                }
                global.mod_map_gp_prev[(si2 * 12) + gi2] = cur_g;
            }
        }
    }

    if (picked_gp >= 0)
    {
        if (is_move_row)
        {
            if (picked_gp == global.mod_gp_b1)
            {
                global.mod_map_listening = 0;
                global.mod_map_cooldown = 8;
                control_clear(0);
                control_clear(1);
                snd_play(snd_squeak);
                return 0;
            }
            return 0;
        }

        global.mod_gp_slot = picked_slot;
        global.mod_last_input = 1;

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

        if (global.osflavor >= 4)
        {
            global.button0 = global.mod_gp_b0;
            global.button1 = global.mod_gp_b1;
            global.button2 = global.mod_gp_b2;
        }

        mod_prompts_save();
        snd_play(snd_select);
        control_clear(0);
        control_clear(1);
        global.mod_map_listening = 0;
        global.mod_map_cooldown = 8;
        return 0;
    }

    // Legacy WinMM joystick fallback
    if (!any_modern_gp && obj_time.j_ch > 0 && leg_cnt > 0)
    {
        var picked_leg = -1;
        for (var li2 = 1; li2 <= leg_cnt; li2 += 1)
        {
            var cur_l = joystick_check_button(obj_time.j_ch, li2);
            if (picked_leg < 0 && cur_l && !global.mod_map_leg_prev[li2])
            {
                picked_leg = li2;
            }
            global.mod_map_leg_prev[li2] = cur_l;
        }

        if (picked_leg > 0)
        {
            if (is_move_row)
            {
                if (picked_leg == global.button1)
                {
                    global.mod_map_listening = 0;
                    global.mod_map_cooldown = 8;
                    control_clear(0);
                    control_clear(1);
                    snd_play(snd_squeak);
                    return 0;
                }
                return 0;
            }

            global.mod_last_input = 1;
            var old_leg = -1;
            if (global.mod_map_cursor == 0) old_leg = global.button0;
            else if (global.mod_map_cursor == 1) old_leg = global.button1;
            else if (global.mod_map_cursor == 2) old_leg = global.button2;

            if (global.mod_map_cursor == 0)
            {
                if (global.button1 == picked_leg) global.button1 = old_leg;
                if (global.button2 == picked_leg) global.button2 = old_leg;
                global.button0 = picked_leg;
            }
            else if (global.mod_map_cursor == 1)
            {
                if (global.button0 == picked_leg) global.button0 = old_leg;
                if (global.button2 == picked_leg) global.button2 = old_leg;
                global.button1 = picked_leg;
            }
            else if (global.mod_map_cursor == 2)
            {
                if (global.button0 == picked_leg) global.button0 = old_leg;
                if (global.button1 == picked_leg) global.button1 = old_leg;
                global.button2 = picked_leg;
            }
            else if (global.mod_map_cursor == 3)
            {
                global.mod_leg_sprint = picked_leg;
            }
            else if (global.mod_map_cursor == 4)
            {
                global.mod_leg_quicksave = picked_leg;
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

// Menu navigation (keyboard arrows / remapped movement keys + gamepad dpad/stick synthesized by obj_time_Step_1)
var nav_down = keyboard_check_pressed(vk_down);
var nav_up = keyboard_check_pressed(vk_up);

if (nav_down)
{
    global.mod_map_cursor = (global.mod_map_cursor + 1) % row_count;
    if (global.mod_map_cursor == 0)
    {
        global.mod_map_scroll = 0;
    }
    else if (global.mod_map_cursor >= global.mod_map_scroll + visible_rows)
    {
        global.mod_map_scroll = global.mod_map_cursor - visible_rows + 1;
    }
    snd_play(snd_squeak);
    keyboard_clear(vk_down);
}
if (nav_up)
{
    global.mod_map_cursor = (global.mod_map_cursor + row_count - 1) % row_count;
    if (global.mod_map_cursor == row_count - 1)
    {
        global.mod_map_scroll = max_scroll;
    }
    else if (global.mod_map_cursor < global.mod_map_scroll)
    {
        global.mod_map_scroll = global.mod_map_cursor;
    }
    snd_play(snd_squeak);
    keyboard_clear(vk_up);
}

if (control_check_pressed(0))
{
    if (global.mod_map_cursor <= 8)
    {
        global.mod_map_listening = 1;
        global.mod_map_wait_release = 1;
        global.mod_map_timer = 150;
        snd_play(snd_select);
        control_clear(0);
    }
    else if (global.mod_map_cursor == 9)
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
