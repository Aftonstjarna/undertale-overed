ossafe_ini_open("achievements.ini");
for (var i = 0; i < global.ach_count; i += 1)
{
    ini_write_real("Trophies", global.ach_id[i], global.ach_unlocked[i]);
}
ossafe_ini_close();
