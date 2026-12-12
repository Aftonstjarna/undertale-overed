// Cycles border ID over available options (0..10 base, + 11 ANIME / 12 DOG / 13 XBOX when extracted).
var cur = argument0;
var dir = argument1;
var nid = cur;
repeat (14)
{
    nid = (nid + dir + 14) % 14;
    if (nid <= 10) return nid;
    if (nid == 11 && sprite_get_width(spr_mod_border_anime) >= 960) return nid;
    if (nid == 12 && sprite_get_width(spr_mod_border_dog) >= 960) return nid;
    if (nid == 13 && sprite_get_width(spr_mod_border_xbox) >= 960) return nid;
}
return 0;
