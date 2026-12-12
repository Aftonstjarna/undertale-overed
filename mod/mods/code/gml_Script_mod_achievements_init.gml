global.ach_count = 30;
global.ach_q_head = 0;
global.ach_q_tail = 0;
global.ach_toast_active = -1;
global.ach_toast_timer = 0;

for (var qi = 0; qi < 64; qi += 1)
{
    global.ach_q[qi] = -1;
}

// 0: Platinum
global.ach_id[0] = "platinum";
global.ach_rank[0] = 3;
global.ach_name[0] = "Don't You Have Anything Better to Do?";
global.ach_desc[0] = "Obtain all other Undertale trophies.";

// 1-4: Item trophies
global.ach_id[1] = "item_1";
global.ach_rank[1] = 0;
global.ach_name[1] = "Don't Worry, I Have Lots of Ideas for Trophies";
global.ach_desc[1] = "Get an item.";

global.ach_id[2] = "item_2";
global.ach_rank[2] = 0;
global.ach_name[2] = "Like Getting Items";
global.ach_desc[2] = "Get two items.";

global.ach_id[3] = "item_3";
global.ach_rank[3] = 0;
global.ach_name[3] = "Or Getting More Items";
global.ach_desc[3] = "Get three items.";

global.ach_id[4] = "item_4";
global.ach_rank[4] = 1;
global.ach_name[4] = "Help Me, I'm Out of Ideas";
global.ach_desc[4] = "Get four items.";

// 5-14: Progression trophies
global.ach_id[5] = "ruins";
global.ach_rank[5] = 0;
global.ach_name[5] = "Ruins";
global.ach_desc[5] = "Enter the Ruins.";

global.ach_id[6] = "mouse";
global.ach_rank[6] = 0;
global.ach_name[6] = "Mouse";
global.ach_desc[6] = "Reach the mouse hole in the Ruins.";

global.ach_id[7] = "tundra";
global.ach_rank[7] = 0;
global.ach_name[7] = "Exodus";
global.ach_desc[7] = "Arrive at Snowdin.";

global.ach_id[8] = "spaghetti";
global.ach_rank[8] = 1;
global.ach_name[8] = "Manna";
global.ach_desc[8] = "Get to the Spaghetti save point in Snowdin.";

global.ach_id[9] = "water";
global.ach_rank[9] = 1;
global.ach_name[9] = "Midpoint";
global.ach_desc[9] = "Arrive at Waterfall.";

global.ach_id[10] = "rain";
global.ach_rank[10] = 1;
global.ach_name[10] = "Rain";
global.ach_desc[10] = "Reach the place where it rains.";

global.ach_id[11] = "fire";
global.ach_rank[11] = 1;
global.ach_name[11] = "Final Stretch";
global.ach_desc[11] = "Enter Hotland.";

global.ach_id[12] = "fire_2";
global.ach_rank[12] = 1;
global.ach_name[12] = "Final Stretch II";
global.ach_desc[12] = "Reach Hotland 2F.";

global.ach_id[13] = "fire_3";
global.ach_rank[13] = 2;
global.ach_name[13] = "Final Stretch III";
global.ach_desc[13] = "Reach Hotland 3F.";

global.ach_id[14] = "core";
global.ach_rank[14] = 2;
global.ach_name[14] = "Good Luck";
global.ach_desc[14] = "Reach the second save point in the CORE.";

// 15-29: Dog Shrine Dognation Levels 1-15
var g_reqs;
g_reqs[0] = 2;
g_reqs[1] = 6;
g_reqs[2] = 12;
g_reqs[3] = 20;
g_reqs[4] = 30;
g_reqs[5] = 43;
g_reqs[6] = 59;
g_reqs[7] = 78;
g_reqs[8] = 100;
g_reqs[9] = 125;
g_reqs[10] = 155;
g_reqs[11] = 190;
g_reqs[12] = 230;
g_reqs[13] = 280;
g_reqs[14] = 350;

for (var d = 0; d < 15; d += 1)
{
    var idx = 15 + d;
    var rk = 0;
    if (d >= 8 && d <= 11)
    {
        rk = 1;
    }
    else if (d >= 12)
    {
        rk = 2;
    }
    global.ach_id[idx] = "donate_" + string(d + 1);
    global.ach_rank[idx] = rk;
    global.ach_name[idx] = "Dognation Level " + string(d + 1);
    global.ach_desc[idx] = "Donate " + string(g_reqs[d]) + "G to the Dog Shrine.";
}

for (var i = 0; i < global.ach_count; i += 1)
{
    global.ach_unlocked[i] = 0;
}

if (ossafe_file_exists("achievements.ini"))
{
    ossafe_ini_open("achievements.ini");
    for (var i = 0; i < global.ach_count; i += 1)
    {
        if (ini_read_real("Trophies", global.ach_id[i], 0) != 0)
        {
            global.ach_unlocked[i] = 1;
        }
    }
    ossafe_ini_close();
}

// Re-check Platinum in case all 29 others are already unlocked
if (global.ach_unlocked[0] == 0)
{
    var all_done = 1;
    for (var i = 1; i < global.ach_count; i += 1)
    {
        if (global.ach_unlocked[i] == 0)
        {
            all_done = 0;
            break;
        }
    }
    if (all_done == 1)
    {
        global.ach_unlocked[0] = 1;
    }
}
