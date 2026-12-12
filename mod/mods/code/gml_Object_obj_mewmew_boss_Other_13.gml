true_battle = 1;
with (obj_mewmew_body) true_battle = 1;
true_con = 5;
global.myfight = 0;
global.mnfight = 1;
if (file_exists("mus_mewmew.ogg") || file_exists(working_directory + "mus_mewmew.ogg"))
    global.batmusic = mus_mewmew_ext;
else
    global.batmusic = mus_mewmew;
global.monstername[0] = scr_ctext("monstername_77b");
caster_loop(global.batmusic, 0.8, 0.95);
