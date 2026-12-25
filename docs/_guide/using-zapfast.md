---
title: Using ZapFast
description: Send messages and use attachments, interactive messages, voice messages, and keyboard shortcuts.
redirect_from:
  - /using-fastsapp/
nav_order: 3
---

## Writing

Enter sends and Shift+Enter adds a line. Turn off **Enter sends** in Settings
to make Enter add a line and send with Ctrl+Enter (Command+Enter on macOS).
`*bold*`, `_italic_`, `~strike~`, and ```` ```monospace ```` ```` format
like WhatsApp, and a message of nothing but emoji shows large. Select text in
the composer and right-click for **Bold**, **Italic**, **Strikethrough**, or
**Monospace**. Spaces at the edges of the selection stay outside the markers,
and bold, italic and strikethrough mark each selected line. Formatting keeps
the text selected and can be undone.
Mentions in a group are written with `@`. Choose **all** to mention
everyone when the group's member list is available: the message shows `@all`,
highlighted like any other mention.
Portuguese also accepts `@todos`, and each other language accepts its own
word; the sent message still shows `@all`. In a group of more than 32
people, only admins can mention everyone. People are notified as they are
for any mention. Edits update the visible mentions. Editing an existing `@all`
mention does not notify everyone again; adding `@all` in an edit requests a new
notification. Forwarding or quoting an `@all` message does not notify everyone
again. A forwarded message notifies nobody it mentions: each mention is
written out as the name that person has in ZapFast (their contact name, the
name on their profile, or their number).
A group where an unread message mentions you, or everyone, shows **@**
beside its unread count in the chat list, even when muted, and opening it shows
the oldest unread mention. The smiley opens emoji
(searchable), GIFs, and stickers,
including the stickers used on the phone.

Right-click a message to reply, react with any emoji, edit, forward, delete, or
check when it was sent, delivered, and read. The reaction row has a **+** that
opens the full emoji picker. Hover over a reaction to see who added it. When
someone reacts to one of your messages, the chat moves to the top of the list.
In a group, the chat list previews a reaction only when it is yours or on one of
your messages; other reactions leave the last message there.
Editing uses the composer. Press Escape to cancel. If WhatsApp refuses an
edit, the message keeps its earlier text.

While you type, Escape closes what is open above the message field, one at a
time: suggestions, staged files, an edit, a link preview or a reply. With
nothing left there, it does nothing, and the chat stays open. Click outside the
field first to close the chat with Escape.

**Development builds** also show when your message was delivered and read when
you click its time or ticks, as on WhatsApp.

Double-click beside a message, or on its edge, to reply to it. A double-click
on its text still selects the word.

## Stickers

The sticker tab works like WhatsApp's: a row of tabs holds **Recent**
(the clock), **Favorites** (the star), each of your packs, and **+** for
adding more. ZapFast adds **Received** (the speech bubble) after Favorites.
Click a sticker to send it. Animated stickers play on hover.

The emoji button opens the picker on Emoji, GIFs or Stickers, whichever you
used last.

**Recent** holds the stickers you sent, not the ones you received.
Right-click one to take it out of Recent here and on your phone. A sticker
you sent long ago may be gone from WhatsApp's servers: it joins Recent once
you click it in its chat, which asks your phone for it again.

**Received** holds the stickers people sent you that are already
downloaded, newest first, each once. Stickers already in Recent or
Favorites, and stickers from locked chats, stay out of it.

Right-click a sticker in a chat or the picker to add it to your
**Favorites**. Favorites stay in sync with your phone: a sticker you favorite
or unfavorite on either side follows on the other.

Click a downloaded sticker in a chat to see it on its own, larger and playing
if it is animated, with **Add to favorites** or **Remove from favorites** below
it. Click the sticker or outside it, or press Escape, to close it.

Type in the search field to find stickers by emoji (😂), by a word that names
an emoji ("laugh", "duck"), or by pack name. Stickers carry the emojis they
express in their metadata, as WhatsApp's own stickers do.

Under **+**, paste a `signal.art` link from
[signalstickers.org](https://signalstickers.org) (or click **Find packs**), or
open a `.wastickers` file, to import a pack. Signal packs keep each sticker's
emoji. Open a pack's tab and use its delete button to remove it; ZapFast asks
first, since that deletes the pack's files. Packs are stored as WebP files on
your computer.

A WhatsApp sticker pack someone shares in a chat shows its name, publisher,
and size. Click **View stickers** to download and look at it, and **Add to my
stickers** to keep it as a pack here. To share one of your packs, open its tab
and click the send arrow beside its name: it goes to the open chat as a
WhatsApp sticker pack of up to 60 stickers, with each sticker's emojis.
A shared pack or `.wastickers` file is read up to 8 MB per sticker and 64 MB
in all once unpacked; stickers past that are left out.

You can also make packs of your own: type a name under **Make your own** and
click **Create pack**. Right-click any sticker and choose one of your packs in
the menu to add it; a check mark shows the packs it is already in, and
choosing a checked one takes it back out. A pack keeps its own copy of each
sticker, named by the sticker's content, so the same picture is added once
however many chats it came from. Deleting a pack removes its copies and leaves
your favorites and other packs alone.

To make a sticker from a picture, click **Make a sticker from a picture…**
under **+** and choose a PNG, JPEG, WebP, or GIF. Drag the square to choose
the part you want and use **Size** to resize it. A picture with a transparent
background keeps it unless you turn that off, and then the background becomes
white. Type the emojis that describe it, for search here and for WhatsApp's
sticker suggestions, then **Send** it to the open chat or **Add to favorites**.
The sticker is a 512 × 512 WebP under WhatsApp's 100 KB limit.

## Attachments

Paste a picture or copied files, drop files on the window, or select them with
the paperclip.
A pasted or dropped attachment is ready at once, so the send key sends it even
when pressed straight after pasting, and a quick Ctrl+V tap pastes a picture
just as a held one does. Other text fields, such as search, paste only text,
and nothing is staged while a menu, the picker, a recording, or a full-size
video is open.

To send a photo from your camera, choose **Take photo** in the composer's **+**
menu. The camera opens over the window; click the round button or press Enter
to take the photo, or press Escape or the close button to leave without one.
The camera shows you as a mirror does, and the photo is taken just as shown.
The photo goes to the review area and the cropper opens on it, so you can crop
or turn it, then add a caption and send it as any other picture. ZapFast uses
the first camera it finds, and the camera turns off once the photo is taken,
the camera is closed, or you leave the chat.

They stay above the composer until you send them, with the typed text as a
caption. Press Escape or click a file's close button to remove it. Incoming
non-sticker attachments up to 64 MiB download when they enter view if automatic
downloads are on, or on click. Visible stickers download automatically up to the
same limit. If an attachment has expired, ZapFast asks your phone to
upload it again. A live-location share shows the position this linked device received;
WhatsApp sends later positions only to the phone. ZapFast marks when newer
positions are available there, but cannot follow the moving location here.

A motion photo has a play button in its corner. Click it to download the short
clip to the local cache and play it over the photo, muted and in a loop; click
again to return to the photo. In the photo's preview, the play button among
the buttons at the top plays the clip over the whole window with sound. The
clip follows the same download limit.

## Interactive messages

Business templates and button messages show their image or document above the
formatted text, with options in separate rows below the timestamp. Lists open a
grouped choice dialog, and carousels show separate image cards in a horizontal
strip. You can select the message body, use **Copy text** to include its option
labels, and find these messages through search.

- **Web links** have an external-link icon. Click one to open it in your browser,
  or focus it with the keyboard and press Enter.
- **Reply buttons** send the selected response immediately, quoting the original
  message. ZapFast includes the option identifier so the business can recognize
  the choice. Legacy buttons, hydrated templates, and native-flow quick replies
  are supported.
- **Simple lists** open a dialog with section headings and descriptions. Select an
  item to send it. Legacy single-select lists and native-flow `single_select`
  menus are supported. Opening or dismissing the dialog does not send anything.
- **Copy-code buttons** copy the supplied code to your clipboard without sending
  a message.
- **Unavailable options** have a phone icon and muted text. Forms, payments,
  shopping flows, calls, and carousel choices need WhatsApp Web or your phone.
  Hover over an option to see its explanation. Unsupported or incomplete actions
  never send a guessed text response.

Replies require a connection and a writable chat, and cannot be sent to your own
outgoing cards. During a send, the card waits for its result before accepting
another reply. A failed send shows the normal failure status and allows another
attempt.

**Replies from your other devices** appear as ordinary replies, with a quote
when the original message is included.

Images and documents follow the same automatic-download setting, size limit,
and retry behavior as other photos and files. Click a downloaded image or
document to open it. Documents, including PDFs, show their filename; supported
files open in your default app, and other files can be shown in their folder.

| Dark theme | Light theme |
| --- | --- |
| ![Synthetic business message with an image, three reply buttons, a quoted reply, and a website link in the dark theme](/screenshot-interactive-media.png) | ![The same synthetic interactive messages in the light theme](/screenshot-interactive-light.png) |

![Synthetic reply, list-selection, copy-code, and unavailable-form actions](/screenshot-interactive-actions.png)

All screenshots use offline demo content.

Previously unsupported messages are recovered automatically from the local
archive when their original data is available and they have not been edited.
Existing cards gain their supported actions too. You do not need to link again.
Edited messages keep their current text, and downloaded images and documents
stay available.

Embedded videos, carousel documents, and templates containing only
a reference to server-side text still need another client. A **More content in
WhatsApp Web or on your phone** note marks content ZapFast cannot display.
Interactive messages cannot yet be forwarded from ZapFast.

### Lists, polls, and carousels

Lists open a centered dialog, like **Show votes**, with the message's title,
sections, option names, and descriptions.
Click an option or focus it and press Enter to send that selection. Close the
dialog or press Escape to leave without choosing.

Poll options show a result track even before votes arrive, and your selection
has a checkmark. **Show votes** opens participant names and vote times. If phone
history is still arriving, the dialog explains that earlier votes may be missing.
New polls received live start at zero without requesting earlier votes. Polls
received from history or while offline still recover results from the phone.
Polls archived by older builds may also need this recovery because those builds
did not retain whether the poll originally arrived live.

Carousel messages keep each card's image, text, and actions together. The timestamp
sits below the last card when the strip fits. When cards extend beyond the view,
round previous/next arrows appear over the strip. Click an arrow or focus it and
press Enter to move one card at a time. The arrows disappear at their respective
ends; **Shift + mouse wheel** and horizontal touchpad scrolling remain available
over the cards, without a bottom scrollbar. Image downloads follow your automatic-download
setting. Web links and copy-code buttons work; calls and unsupported carousel
reply actions remain unavailable.

| Carousel cards | Poll result details |
| --- | --- |
| ![Synthetic carousel with separate image cards and local actions](/screenshot-carousel.png) | ![Synthetic poll results showing participants and vote times](/screenshot-poll-results.png) |

| Grouped list dialog | Poll selection and results |
| --- | --- |
| ![Synthetic list dialog with section headings, descriptions and option selectors](/screenshot-interactive-list.png) | ![Synthetic poll with vote counts, result tracks and the selected answer](/screenshot-poll-voted.png) |

![Synthetic carousel cards in the light theme](/screenshot-carousel-light.png)

## Voice messages

Voice messages play in the chat with a seekable waveform; audio files show a
music icon and a seek bar instead. The chip beside the waveform or seek bar
cycles the playback speed between 1x, 1.5x, and 2x. Right-click the
message for every speed, including 1.25x and 1.75x. The choice is remembered
for later messages. When a voice message ends, playback carries on through the
voice messages right after it that you have not heard yet, as on the phone;
any other message ends the run. The speaker's pitch stays the same at every
speed. The first play sends
a played receipt. A voice message you have not
heard yet shows a dot beside its length; it goes away once you play it here or
on another device. When the composer is empty, the send button becomes a
microphone. Press Enter or the send button to send the recording, or Escape or
the delete button to discard it. ZapFast raises the volume of quiet recordings.
Starting a reply before recording includes the quoted message.

## Updates

**Updates** in the rail (`Ctrl+Shift+3`, Command on macOS) shows the
number's status updates, the stories WhatsApp keeps for 24 hours. Each person
who posted appears once, **My status** first and the rest by their newest
post, with a green ring while there is something you have not seen. Both the
list and the viewer use the name saved in your contacts, if there is one.
Click a row to open their posts and step through them with the arrows on the
post or the left and right arrow keys. A post you see on screen is marked seen
here, and the read receipt goes to the poster when read receipts are on for the
number and its privacy setting allows them, as for chat messages. One you watch
on your phone is marked seen here too. A status you
posted from any of your devices appears under **My status**. A post's picture
downloads in the background. A video downloads once you open its post and
then plays there, with the controls a video in a chat has (pause, seek, sound
and speed); once it ends, click it to play it again. A picture or video that
could not be downloaded offers **Try again** while the post is live. Posts
older than 24 hours disappear on their own, even while the page stays open.

The **New status** button in the list's header opens the composer. Write text
and pick one of the background colours, or add a picture with the picture
button and an optional caption. **Post** sends it to the audience your phone's
status privacy setting names: all contacts, only some, or everyone but some.
A restricted audience that resolves to nobody refuses the post rather than
sending it wider. If your phone has not sent its status privacy setting to
this computer yet, or it excludes someone this computer cannot match to a
contact yet, posting says so rather than guessing who may see it. Replying to
a status is not supported yet.

## Copying

Select and copy any message text. You can begin dragging in the padding around
the text instead of landing precisely on a letter. A selection across messages
uses WhatsApp's sharing format:

```
[18:21, 8/30/2026] Ada Lovelace: Hello from France!
[18:27, 8/30/2026] You: Sure, I will take a look
```

To copy whole messages, choose **Select** from a message's menu (or
Command-click on macOS, Ctrl-click elsewhere), then select the other messages
you want. Press `Cmd+C` on macOS or `Ctrl+C` elsewhere. The clipboard includes
only the selected messages, in chat order, using the same sharing format,
even if some have scrolled off-screen. Attachments contribute a text label and
any caption; their files are not copied. Copying keeps the selection open.

## Chats

Someone without a saved contact or profile name shows as their phone number. In
a group that hides numbers, WhatsApp sends only a masked one such as
`+233∙∙∙∙∙∙42`, and ZapFast shows that until WhatsApp reveals the whole number.

To find a contact in **New chat**, type part of their name or number. Each
word you type matches the start of a word in the name, in order: `will shak`
finds William Shakespeare, and `j d` finds John Doe. A plain part of the name
also works, such as `liam`.

A narrow window shows the chat list or the open chat, not both. The **Back**
arrow at the left of the chat's header, before its picture, returns to the list,
as Escape does.

You can paste a WhatsApp chat link into **New chat** or the search bar: a
`wa.me`, `api.whatsapp.com`, `web.whatsapp.com/send` or `whatsapp://send` link
with a phone number. **Open chat with** that number appears at the top; click it
or press Enter. The link's `text=` template lands in the composer without being
sent, and never replaces a draft you wrote.

To message someone without saving their number, open **New chat**, choose
**Add contact**, enter the number with its country code, leave the name blank,
and choose **Message**. A leading `+`, spaces, hyphens and brackets are fine;
anything else, such as an extension, is refused rather than dropped. ZapFast
asks WhatsApp whether the number is registered before it opens the chat, and
a failed check can be retried. Add a name instead to save the contact.

The search bar finds chats by name, number, or latest message; searches all
messages stored on this computer; and finds contacts without an existing chat.
Use `↑`/`↓` to select a matching chat and Enter to open it ready for typing.
Click a message result to jump to it, or a contact to start a chat. Use
`Alt+↑/↓`, or `Ctrl+Shift+[` and `Ctrl+Shift+]` as in WhatsApp, to switch chats
without leaving the composer (Command instead of Ctrl on macOS). Within an open
chat, `PgUp`/`PgDn` scroll by about a page, and `Home`/`End` jump to the top or
the newest message (when the input is empty).

With a mouse that has them, the **Back** and **Forward** side buttons step
through the places you have visited, as in a browser: between chats, and
between the chat list, Settings, and the wallpaper picker. Forward repeats a
step until you visit something new. The buttons do nothing while a dialog,
menu, or other overlay is open; close it first, with Escape or its own button.

Sending while reading older messages keeps your place. Use the
newest-message button or `End` to return to the latest message when you are
ready. After you send, the chat moves to the top of the chat list, and the list
follows it there when it was already at or near the top. Scrolled further down,
working through older chats, the list keeps your place.
Under the **Favorites** chip, the list keeps the phone's order and stays in place.

A shared contact message shows the name from its vCard. When the card names a
WhatsApp account, **Chat** opens a private conversation with it and, if the
person is not already in ZapFast's contacts, **Add** saves them, adding them to
your phone's contacts if you chose that for the last contact you added. Under the
name the card shows the WhatsApp number those buttons use, which is the one
WhatsApp attached to the card even where the card writes another; a card with
only a local number shows that number.

Profile pictures are cached on this computer. Opening a chat asks WhatsApp
for the chat's small picture again when the cached copy is more than 15
minutes old, and the details panel does the same for the full-size picture the
first time it opens for a chat. A changed picture replaces the old one in
place, so the cached copy stays visible until the new one arrives. Each size is
checked at most once every 15 minutes, so reopening chats does not keep asking.
Pictures are asked for a few at a time, and all of them wait a while when
WhatsApp asks to slow down.

The contact or group details, opened from the chat header or by right-clicking
a chat in the list, show a chat's disappearing-messages timer, or **Off** once
it has been turned off. Change the timer on your phone; messages you send from
ZapFast follow it. Messages you receive stay in ZapFast's archive after they
disappear on your other devices.

The chips under the search bar narrow the list to **Unread**, **Private**
(one-to-one chats), or **Groups**. A chip with unread chats shows how many it
has. Click the active chip again, or **All**, to see every chat. The
filter applies only to this list: search and the archive still show everything.
ZapFast remembers the chip or label each account last showed and comes back
to it at the next start.

Right-click a chat to pin, archive, or mute it for eight hours, one week, or
indefinitely. These changes also apply on your phone. `Ctrl+E` (Command+E on
macOS) archives the open chat, or unarchives it from **Archived**, as in
WhatsApp. Archiving and unarchiving need a connection. The chat moves only
after WhatsApp accepts the change. If syncing fails, ZapFast shows an error
and keeps the last confirmed archive state so you can try again. Failed
changes are not queued. Click the chat header to see its picture, number, and group members.

A group's details list its first ten members; when it has more, **View all**
opens a page with every member and a search by name or number. Click a
member to see their details. A person's details also list the groups you are
both in: the first five show at first, and **View all** shows the rest.

Group info also shows the group's description above its members. You can
select and copy its text, and a long description shows its first six lines
and **Read more** for the rest. To change the
description, use your phone.

## Labels

Labels are yours alone. They stay on this computer, they never reach your phone,
and nobody else sees them. They are not WhatsApp Business labels, and ZapFast
does not read or change those. Open **Labels** in any chat's right-click menu
and choose **Manage labels…** to make one, with a name and one of the offered
colours. ZapFast keeps up to twenty.

A chat can wear several labels at once. The **Labels** submenu of a chat's
right-click menu lists them, with a checkmark beside the ones the chat wears;
click one to add or remove it. Deleting a label takes it off every chat and
nothing else; the chats keep their messages.

Once a label exists, a row of label chips appears under the other chips, one
per label, with its colour and the number of unread chats wearing it, followed
by a **+** that opens the label manager. Pick a label to list only the chats
wearing it, channels included. A label is one more chip: picking it lets go of
**Unread** or **Groups**, and picking one of those lets go of the label. Like
the other chips, it does not narrow search or the archive. Click the active
label chip again, or **All**, to see every chat.

A thin rail runs down the left of the chat list: **Chats**, **Calls**,
**Updates** and **Communities** (`Ctrl+Shift+1` to `Ctrl+Shift+4`, Command on
macOS) at the top; **Starred**, **Archived** and **Locked** (while you have
archived or locked chats), **Settings**, and your own picture (the account
switcher) at the
bottom. The one on screen is lit. The chat list's header keeps its title, **New
chat**, and the button beside it (`Ctrl+B`), which hides the list: the chats'
avatars then fill the rail between its top and bottom buttons. Unread chats
show their badge, hovering names a chat, clicking opens it, and `Ctrl+B` or
the button under **Starred** brings the full list back.
In a short window, scroll the rail to reach its lower buttons. Tab and
Shift+Tab bring the focused button into view, too.

Each row in the chat list previews the latest message with a small icon for
calls, documents, photos, videos, voice messages, and other media, dropping
redundant prefixes such as `Document: ` when a file name or caption follows.
Missed and unanswered calls show a red missed-call icon and label.

## Communities

**Communities** in the rail lists the WhatsApp Communities you belong to:
each community, its **Announcements** group, and the groups of it you were
active in last, with **View all** for the rest. ZapFast reads your communities
and their groups from WhatsApp when it connects and keeps them in the
account's archive; the refresh button in the list's header reads them again.

- Click **Announcements** or a group to open its chat beside the list, or a
  group you have not joined to join it. Click a community to see its
  description and every group, with **Join** beside the ones you are not in.
- In a group or Announcements chat of a community, the **Community** button
  in the chat's header switches between its groups or opens the community,
  and **Group info** (or **Community info**) shows a **Community** card.
- In the chat list, a community's groups and Announcements carry a small
  badge with the community's name at the end of their name line; hovering a
  shortened badge shows the full name. The community itself is not a chat, so
  it appears only under **Communities**.
- ZapFast cannot create communities.

## Notifications and the tray

Closing the window keeps ZapFast linked in the tray. Click the tray icon or
launch the app again to reopen it. To quit, use **Quit** in the tray menu or,
on Linux, **Quit ZapFast** in the launcher's right-click menu (KDE Plasma's
task manager and application menu, GNOME's Dash). `zapfast quit` in a terminal
or a script quits the running copy the same way, and does nothing when none
runs.
Launchers that support the Unity Launcher API
show the unread count as a badge on the app icon: KDE Plasma's taskbar, with
**Show badges** enabled in the Task Manager settings, and GNOME's Dash to Dock
or Dash to Panel. Windows overlays a compact unread-message count on ZapFast's
taskbar button while the window is open, using `99+` above 99. Windows must use
its regular taskbar icon size for overlays to appear. The count
does not count toasts remaining in Windows notification history. On Linux and
Windows, notifications show the chat picture. On Linux, Windows, and macOS, a
click on a notification opens the chat at the message it announced. This holds for the 32 most recent tracked notifications on all three platforms;
older notifications remain in system history without a message click listener.
On Linux, when the click brings the window back from the tray, or reopens it
on Wayland to bring it forward, the window uses the activation token the
desktop sent with the click, so GNOME's busy cursor stops as soon as it
appears.
Reading a chat removes its tracked notifications, including Windows toasts.
Fastframe provides the same delivery and cancellation interface on each platform. macOS
asks once for permission to show notifications. On Linux, a notification that arrives while the
window is open behind others also highlights ZapFast in the taskbar until you
switch to it. Muted chats do not send notifications, and
archived chats stay quiet until you unarchive them. You can change both settings.
To keep messages off the screen, turn off **Show message content in
notifications** in Settings: notifications then say only "New message". A chat
with a sound of its own keeps it, except while ZapFast is locked.
Messages that arrive within 5 seconds of a chat's notification make no new
notification or sound, so a burst of messages announces itself once; in a group,
a mention of you or a reply to you still makes its own notification.
To hear less from busy chats, set **Limit repeat notifications** in
**Settings > Notifications** to direct messages, groups, or both: a chat then
sends one notification, then stays quiet for 10 minutes or until you read it,
here or on another device. In a group, a mention of you or a reply to you always notifies.

Press `Ctrl+/` or click the keyboard button under the composer to list all
shortcuts.

## Screen readers

ZapFast announces confirmations, errors, connection changes and history loading
through the screen reader without moving focus. While the app is locked, only
connection and history changes are announced.
