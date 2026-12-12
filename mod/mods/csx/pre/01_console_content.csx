using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using UndertaleModLib;
using UndertaleModLib.Models;

string audioDir = Path.Combine("mods", "console_assets", "audio");
UndertaleAudioGroup defaultGroup = Data.AudioGroups.Count > 0 ? Data.AudioGroups[0] : null;
uint nextInstId = Math.Max(Data.GeneralInfo.LastObj, 200000u) + 1u;

UndertaleSound EnsureEmbeddedWav(string name, string filePath)
{
    var existing = Data.Sounds.ByName(name);
    if (existing != null) return existing;
    var emb = new UndertaleEmbeddedAudio
    {
        Name = Data.Strings.MakeString($"EmbeddedAudio {Data.EmbeddedAudio.Count}"),
        Data = File.ReadAllBytes(filePath)
    };
    Data.EmbeddedAudio.Add(emb);
    int embId = Data.EmbeddedAudio.Count - 1;
    var snd = new UndertaleSound
    {
        Name = Data.Strings.MakeString(name),
        Flags = UndertaleSound.AudioEntryFlags.IsEmbedded | UndertaleSound.AudioEntryFlags.Regular,
        Type = Data.Strings.MakeString(".wav"),
        File = Data.Strings.MakeString(name),
        Effects = 0,
        Volume = 1.0f,
        Pitch = 1.0f,
        AudioGroup = defaultGroup,
        AudioFile = emb,
        AudioID = embId,
        GroupID = 0
    };
    Data.Sounds.Add(snd);
    return snd;
}

UndertaleSound EnsureEmbeddedOgg(string name, string filePath, string fileField)
{
    var existing = Data.Sounds.ByName(name);
    if (existing != null) return existing;
    var emb = new UndertaleEmbeddedAudio
    {
        Name = Data.Strings.MakeString($"EmbeddedAudio {Data.EmbeddedAudio.Count}"),
        Data = File.ReadAllBytes(filePath)
    };
    Data.EmbeddedAudio.Add(emb);
    int embId = Data.EmbeddedAudio.Count - 1;
    var snd = new UndertaleSound
    {
        Name = Data.Strings.MakeString(name),
        Flags = UndertaleSound.AudioEntryFlags.IsCompressed | UndertaleSound.AudioEntryFlags.Regular,
        Type = Data.Strings.MakeString(".ogg"),
        File = Data.Strings.MakeString(fileField),
        Effects = 0,
        Volume = 1.0f,
        Pitch = 1.0f,
        AudioGroup = defaultGroup,
        AudioFile = emb,
        AudioID = embId,
        GroupID = 0
    };
    Data.Sounds.Add(snd);
    return snd;
}

UndertaleSound EnsureAliasSound(string name, string templateName)
{
    var existing = Data.Sounds.ByName(name);
    if (existing != null) return existing;
    var tmpl = Data.Sounds.ByName(templateName);
    var snd = new UndertaleSound
    {
        Name = Data.Strings.MakeString(name),
        Flags = tmpl != null ? tmpl.Flags : UndertaleSound.AudioEntryFlags.Regular,
        Type = Data.Strings.MakeString(tmpl?.Type?.Content ?? ".ogg"),
        File = Data.Strings.MakeString(tmpl?.File?.Content ?? (name + ".ogg")),
        Effects = 0,
        Volume = 1.0f,
        Pitch = 1.0f,
        AudioGroup = tmpl?.AudioGroup ?? defaultGroup,
        AudioFile = tmpl?.AudioFile,
        AudioID = tmpl != null ? tmpl.AudioID : -1,
        GroupID = tmpl != null ? tmpl.GroupID : 0
    };
    Data.Sounds.Add(snd);
    return snd;
}

UndertaleSound EnsureExternalOgg(string name, string fileField)
{
    var existing = Data.Sounds.ByName(name);
    if (existing != null) return existing;
    var snd = new UndertaleSound
    {
        Name = Data.Strings.MakeString(name),
        Flags = UndertaleSound.AudioEntryFlags.Regular,
        Type = Data.Strings.MakeString(".ogg"),
        File = Data.Strings.MakeString(fileField),
        Effects = 0,
        Volume = 1.0f,
        Pitch = 1.0f,
        AudioGroup = defaultGroup,
        AudioFile = null,
        AudioID = -1,
        GroupID = 0
    };
    Data.Sounds.Add(snd);
    return snd;
}

if (Directory.Exists(audioDir))
{
    foreach (string wavName in new[] { "snd_slot_bigiwn", "snd_slot_get", "snd_slot_set", "snd_slot_start", "snd_slot_win" })
    {
        string p = Path.Combine(audioDir, wavName + ".wav");
        if (File.Exists(p))
            EnsureEmbeddedWav(wavName, p);
        else
            EnsureAliasSound(wavName, "snd_select");
    }

    string xboxOgg = Path.Combine(audioDir, "mus_dogshrine_xbox.ogg");
    if (File.Exists(xboxOgg))
        EnsureEmbeddedOgg("mus_dogshrine_xbox", xboxOgg, "mus_dogshrine_xbox.ogg");
    else
        EnsureAliasSound("mus_dogshrine_xbox", "mus_dogshrine_1");

    string mewOgg = Path.Combine(audioDir, "mus_mewmew.ogg");
    if (File.Exists(mewOgg))
        EnsureEmbeddedOgg("mus_mewmew", mewOgg, "mus_mewmew.ogg");
    else
        EnsureAliasSound("mus_mewmew", "mus_dummybattle");

    string sealOgg = Path.Combine(audioDir, "mus_sfx_dogseal.ogg");
    string sealWav = Path.Combine(audioDir, "mus_sfx_dogseal.wav");
    if (File.Exists(sealOgg))
        EnsureEmbeddedOgg("mus_sfx_dogseal", sealOgg, "mus_sfx_dogseal.ogg");
    else if (File.Exists(sealWav))
        EnsureEmbeddedWav("mus_sfx_dogseal", sealWav);
    else
        EnsureAliasSound("mus_sfx_dogseal", "snd_noise");
}
else
{
    foreach (string wavName in new[] { "snd_slot_bigiwn", "snd_slot_get", "snd_slot_set", "snd_slot_start", "snd_slot_win" })
        EnsureAliasSound(wavName, "snd_select");
    EnsureAliasSound("mus_dogshrine_xbox", "mus_dogshrine_1");
    EnsureAliasSound("mus_mewmew", "mus_dummybattle");
    EnsureAliasSound("mus_sfx_dogseal", "snd_noise");
}

EnsureExternalOgg("mus_mewmew_ext", "mus_mewmew.ogg");
EnsureExternalOgg("mus_dogshrine_xbox_ext", "mus_dogshrine_xbox.ogg");

UndertaleGameObject EnsureObject(string name, string parentName, bool solid, bool visible, bool persistent, int depth)
{
    var existing = Data.GameObjects.ByName(name);
    if (existing != null) return existing;
    var obj = new UndertaleGameObject
    {
        Name = Data.Strings.MakeString(name),
        ParentId = parentName != null ? Data.GameObjects.ByName(parentName) : null,
        Solid = solid,
        Visible = visible,
        Persistent = persistent,
        Depth = depth,
        CollisionShape = CollisionShapeFlags.Box
    };
    Data.GameObjects.Add(obj);
    return obj;
}

EnsureObject("obj_hearthalf", null, false, true, false, 0);
EnsureObject("obj_mewmew_body", null, false, true, false, 0);
EnsureObject("obj_halfbullet_gen", null, false, true, false, 0);
EnsureObject("obj_mewmew_boss", "obj_monsterparent", false, true, false, 0);
EnsureObject("obj_dogshrine2", null, false, true, false, 0);
EnsureObject("obj_halfbullet", null, false, true, false, 0);
EnsureObject("obj_dogshrine_door", null, false, true, false, 0);
EnsureObject("obj_mewmew_npc", "obj_solidnpcparent", true, true, false, 0);
EnsureObject("obj_dogmarker", null, false, true, false, 0);
EnsureObject("obj_dogdozer", null, false, true, false, 0);
EnsureObject("obj_dogshrine3", null, false, true, false, 0);
EnsureObject("obj_inuslot", "obj_interactable", false, true, false, 0);
EnsureObject("obj_ds3_particle", null, false, true, false, 0);
EnsureObject("obj_ds3_marker", null, false, true, false, 0);
EnsureObject("obj_ds3_intro", null, false, true, false, 0);
EnsureObject("obj_ds3_donationlist", null, false, true, false, 0);
EnsureObject("obj_ds3_numberpicker", null, false, true, false, 0);
EnsureObject("obj_ds3_box", "obj_interactable", false, true, false, 0);
EnsureObject("obj_mod_shrine_picker", null, false, true, false, -100000);

// Create 1x1 placeholder SPRT entries for optional console borders not yet extracted
// so GML references compile cleanly and runtime sprite_get_width() checks detect availability.
void EnsureMissingBorderStub(string sprName)
{
    if (Data.Sprites.ByName(sprName) != null) return;
    if (File.Exists(Path.Combine("mods", "textures", sprName + ".png"))) return;
    var sp = new UndertaleSprite
    {
        Name = Data.Strings.MakeString(sprName),
        Width = 1,
        Height = 1
    };
    Data.Sprites.Add(sp);
}

EnsureMissingBorderStub("spr_mod_border_xbox");
EnsureMissingBorderStub("spr_mod_border_anime");
EnsureMissingBorderStub("spr_mod_border_dog");
EnsureMissingBorderStub("spr_mod_border_sepia_glow");
for (int si = 1; si <= 9; si++)
{
    EnsureMissingBorderStub($"spr_mod_border_sepia_{si}a");
    EnsureMissingBorderStub($"spr_mod_border_sepia_{si}b");
}

void AddInst(UndertaleRoom rm, string objName, int x, int y, float sx = 1f, float sy = 1f)
{
    var objDef = Data.GameObjects.ByName(objName);
    if (objDef == null)
        throw new Exception($"Missing GameObject {objName} while building {rm.Name.Content}");
    var inst = new UndertaleRoom.GameObject
    {
        X = x,
        Y = y,
        ObjectDefinition = objDef,
        InstanceID = nextInstId++,
        ScaleX = sx,
        ScaleY = sy,
        Color = 0xFFFFFFFF,
        Rotation = 0f
    };
    rm.GameObjects.Add(inst);
}

UndertaleRoom CreateConsoleRoom(string name)
{
    var existing = Data.Rooms.ByName(name);
    if (existing != null) return existing;

    var rm = new UndertaleRoom
    {
        Name = Data.Strings.MakeString(name),
        Caption = Data.Strings.MakeString(""),
        Width = 320,
        Height = 240,
        Speed = 30,
        Persistent = false,
        BackgroundColor = 0xFF000000,
        DrawBackgroundColor = false,
        Flags = UndertaleRoom.RoomEntryFlags.EnableViews | UndertaleRoom.RoomEntryFlags.ShowColor
    };
    while (rm.Backgrounds.Count < 8)
        rm.Backgrounds.Add(new UndertaleRoom.Background());
    while (rm.Views.Count < 8)
        rm.Views.Add(new UndertaleRoom.View());

    var v0 = rm.Views[0];
    v0.Enabled = true;
    v0.ViewX = 0;
    v0.ViewY = 0;
    v0.ViewWidth = 320;
    v0.ViewHeight = 240;
    v0.PortX = 0;
    v0.PortY = 0;
    v0.PortWidth = 640;
    v0.PortHeight = 480;
    v0.BorderX = 32;
    v0.BorderY = 32;
    v0.SpeedX = -1;
    v0.SpeedY = -1;
    v0.ObjectId = Data.GameObjects.ByName("obj_mainchara");

    return rm;
}

int shrineIdx = -1;
for (int i = 0; i < Data.Rooms.Count; i++)
{
    if (Data.Rooms[i].Name?.Content == "room_dogshrine")
    {
        shrineIdx = i;
        break;
    }
}
if (shrineIdx < 0)
    throw new Exception("room_dogshrine not found in Data.Rooms");

if (Data.Rooms.ByName("room_dogshrine_ruined") == null)
{
    var rRuined = CreateConsoleRoom("room_dogshrine_ruined");
    AddInst(rRuined, "obj_overworldcontroller", 20, 20);
    AddInst(rRuined, "obj_solidexwide", 33, 60, 1.329114f, 1f);
    AddInst(rRuined, "obj_solidexwide", 40, 180);
    AddInst(rRuined, "obj_solidexwide", 200, 180);
    AddInst(rRuined, "obj_doorXmusicfade", 140, 230);
    AddInst(rRuined, "obj_doorXmusicfade", 160, 230);
    AddInst(rRuined, "obj_markerX", 150, 185);
    AddInst(rRuined, "obj_solidsmall", 180, 60, 6f, 1f);
    AddInst(rRuined, "obj_solidsmall", 120, 40);
    AddInst(rRuined, "obj_solidsmall", 118, 30, 4.2f, 1f);
    AddInst(rRuined, "obj_solidsmall", 180, 45);
    AddInst(rRuined, "obj_solidsmall", 92, 70, 2.7f, 0.75f);
    AddInst(rRuined, "obj_solidsmall", 176, 70, 1.5f, 0.75f);
    AddInst(rRuined, "obj_solidsmall", 124, 60);
    AddInst(rRuined, "obj_solidsmall", 176, 60);
    AddInst(rRuined, "obj_markerB", 150, 55);
    AddInst(rRuined, "obj_mainchara", 150, 150);
    AddInst(rRuined, "obj_solidextall_2", 120, 180);
    AddInst(rRuined, "obj_solidextall_2", 180, 180);
    AddInst(rRuined, "obj_solidextall_2", 280, 60, 1f, 1.75f);
    AddInst(rRuined, "obj_solidextall_2", 20, 40, 1f, 2f);
    AddInst(rRuined, "obj_dogshrine2", 112, 95);
    Data.Rooms.Insert(shrineIdx + 1, rRuined);
}

int ruinedIdx = Data.Rooms.IndexOf(Data.Rooms.ByName("room_dogshrine_ruined"));
if (Data.Rooms.ByName("room_dogshrine_mewmew") == null)
{
    var rMew = CreateConsoleRoom("room_dogshrine_mewmew");
    AddInst(rMew, "obj_overworldcontroller", 20, 20);
    AddInst(rMew, "obj_doorB", 140, 230);
    AddInst(rMew, "obj_doorB", 160, 230);
    AddInst(rMew, "obj_markerA", 150, 185);
    AddInst(rMew, "obj_solidsmall", 100, 180);
    AddInst(rMew, "obj_solidsmall", 80, 60, 1f, 7f);
    AddInst(rMew, "obj_solidsmall", 220, 60, 1f, 6f);
    AddInst(rMew, "obj_solidsmall", 200, 180, 2f, 1f);
    AddInst(rMew, "obj_solidsmall", 100, 60, 6f, 1f);
    AddInst(rMew, "obj_mewmew_npc", 145, 80);
    AddInst(rMew, "obj_mainchara", 150, 150);
    AddInst(rMew, "obj_solidextall_2", 120, 180);
    AddInst(rMew, "obj_solidextall_2", 180, 180);
    Data.Rooms.Insert(ruinedIdx + 1, rMew);
}

int mewIdx = Data.Rooms.IndexOf(Data.Rooms.ByName("room_dogshrine_mewmew"));
if (Data.Rooms.ByName("room_dogshrine_xbox") == null)
{
    var rXbox = CreateConsoleRoom("room_dogshrine_xbox");
    AddInst(rXbox, "obj_overworldcontroller", 20, 20);
    AddInst(rXbox, "obj_solidexwide", 33, 60, 3.329114f, 1f);
    AddInst(rXbox, "obj_solidexwide", 40, 180);
    AddInst(rXbox, "obj_solidexwide", 200, 180);
    AddInst(rXbox, "obj_doorXmusicfade", 140, 230);
    AddInst(rXbox, "obj_doorXmusicfade", 160, 230);
    AddInst(rXbox, "obj_markerX", 150, 185);
    AddInst(rXbox, "obj_solidsmall", 180, 60, 6f, 1f);
    AddInst(rXbox, "obj_markerB", 150, 55);
    AddInst(rXbox, "obj_mainchara", 150, 195);
    AddInst(rXbox, "obj_solidextall_2", 120, 180);
    AddInst(rXbox, "obj_solidextall_2", 180, 180);
    AddInst(rXbox, "obj_solidextall_2", 280, 60, 1f, 1.75f);
    AddInst(rXbox, "obj_solidextall_2", 20, 40, 1f, 2f);
    AddInst(rXbox, "obj_dogshrine3", 112, 95);
    Data.Rooms.Insert(mewIdx + 1, rXbox);
}

if (nextInstId > Data.GeneralInfo.LastObj)
    Data.GeneralInfo.LastObj = nextInstId;

Console.WriteLine($"01_console_content: registered console sounds, objects, and rooms (LastObj={Data.GeneralInfo.LastObj}).");
