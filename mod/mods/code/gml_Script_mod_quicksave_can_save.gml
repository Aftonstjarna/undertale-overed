if (global.inbattle != 0)
{
    return 0;
}
if (!instance_exists(obj_mainchara))
{
    return 0;
}
if (room < room_area1 || room > room_icecave1)
{
    return 0;
}
if (room == room_castle_trueexit || room == room_outsideworld || room == room_undertale_end)
{
    return 0;
}
if (room == room_tundra_sansroom || room == room_tundra_sansroom_dark || room == room_tundra_sansbasement)
{
    return 0;
}
if (room == room_dogshrine)
{
    return 0;
}
return 1;
