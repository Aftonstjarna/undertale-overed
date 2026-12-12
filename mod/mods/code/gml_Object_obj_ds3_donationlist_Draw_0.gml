draw_set_color(c_white);
var xWhiteStart = 50;
var xWhiteEnd = 270;
if (global.language != "en") { xWhiteStart = 30; xWhiteEnd = 290; }
draw_rectangle(xWhiteStart, 8, xWhiteEnd, 232, false);
draw_set_color(c_black);
var xBlackStart = 52;
var xBlackEnd = 268;
if (global.language != "en") { xBlackStart = 32; xBlackEnd = 288; }
draw_rectangle(xBlackStart, 10, xBlackEnd, 230, false);
draw_set_color(c_white);
scr_setfont(fnt_maintext);
var leftColXText = 70;
var rightColXText = 158;
var headerYPos = 24;
if (global.language != "en") { leftColXText = 50; rightColXText = 138; headerYPos = 20; }
draw_text(leftColXText, headerYPos, scr_ctext("obj_ds3_donationlist_0"));
draw_text(rightColXText, headerYPos, scr_ctext("obj_ds3_donationlist_1"));
th[0] = 10;
th[1] = 25;
th[2] = 50;
th[3] = 100;
th[4] = 200;
th[5] = 350;
th[6] = 500;
var conditionsYPos = 40;
var conditionsOffset = 13;
if (global.language != "en") { conditionsYPos = 36; conditionsOffset = 14; }
for (i = 0; i < 7; i += 1)
{
    draw_set_color(c_white);
    if (global.flag[299] >= th[i]) draw_set_color(c_yellow);
    draw_text(leftColXText, conditionsYPos + (conditionsOffset * i), condition[i]);
    if (i == 6)
        draw_text(rightColXText + 2, conditionsYPos + (conditionsOffset * i), prize[i]);
    else
        draw_text(rightColXText, conditionsYPos + (conditionsOffset * i), prize[i]);
}
var conditionsSlotYPos = 53;
if (global.language != "en") conditionsSlotYPos = 47;
for (i = 7; i < 11; i += 1)
{
    draw_set_color(c_white);
    if (global.flag[(305 + i) - 7] == 1) draw_set_color(c_yellow);
    if (global.language == "en")
    {
        draw_text(leftColXText, conditionsSlotYPos + (conditionsOffset * i), condition[i]);
    }
    else
    {
        draw_set_halign(fa_right);
        draw_text(120, conditionsSlotYPos + (conditionsOffset * i), condition[i]);
        draw_set_halign(fa_left);
    }
    if (i == 8 || i == 10)
        draw_text(rightColXText + 2, conditionsSlotYPos + (conditionsOffset * i), prize[i]);
    else
        draw_text(rightColXText, conditionsSlotYPos + (conditionsOffset * i), prize[i]);
}
if (global.language == "en")
{
    if (global.flag[299] != 1)
        laststring = scr_ctext("obj_ds3_donationlist_2") + string(global.flag[299]) + " " + scr_ctext("obj_ds3_donationlist_3");
    else
        laststring = scr_ctext("obj_ds3_donationlist_2") + string(global.flag[299]) + " Coin";
}
else
{
    laststring = scr_ctext("obj_ds3_donationlist_2") + string(global.flag[299]) + scr_ctext("obj_ds3_donationlist_3");
}
if (global.flag[299] >= 500)
{
    laststring = scr_ctext("obj_ds3_donationlist_4");
}
var lastLineText = 72;
var lastLineYText = 210;
if (global.language != "en") { lastLineText = 52; lastLineYText = 206; }
draw_text(lastLineText, lastLineYText, laststring);
