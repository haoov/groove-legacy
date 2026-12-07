# Shared skills and knowledge

What a team shares through Groove: the skills its agents follow and the facts they should know.
It touches three capabilities — Config holds the shared repo, Agent offers its skills, Sessions edits it
like any other repo — and it follows [architecture.md](architecture.md) like every other
feature.

## What it answers

- A skill one person writes reaches the whole team, reviewed like code.
- What one agent learns about the work reaches the others, without the user's own
  preferences.
- An event Groove sees can start an agent without the user, inside limits the user set once.

## The shared repo

**One git repo holds what the team shares.** Settings › Agent names it, by its URL and the
branch it follows. Groove keeps a copy of that branch of its own, under its data directory, apart from
the repo pool: nobody edits it, and the clone the user works in is never touched. The copy
moves to the branch's head when the app starts and when the board is read again; a copy that
cannot move keeps what it held and the feed says why, once. No repo named, nothing is shared.

**A private repo is named by its SSH URL.** Groove runs git with no prompt, so a URL that asks
for a password cannot be read; the refusal says to give the SSH one.

**The repo is a Claude Code plugin marketplace.** Its root holds
`.claude-plugin/marketplace.json`, which lists its plugins, then:

- `plugins/<name>/` — one plugin: its own `.claude-plugin/plugin.json`, named as its entry, and
  `skills/`, one directory a skill with its `SKILL.md`;
- `knowledge/` — one Markdown file a fact.

Groove reads only plugins that stand in the repo itself: an entry whose source is another repo,
or a path outside this one, is refused. The same repo works outside Groove: Claude Code adds it
as a marketplace by itself.

**A change to the repo is a task on it.** The repo is added to a session like any other: a
worktree, a branch, a commit, an MR, a review. The MR is the trust model: a
shared skill is text every teammate's agent obeys, so it is reviewed before it lands.

## Shared skills

**One namespace a plugin, beside `groove` and `user`.** A plugin's name is the namespace of its
skills: `platform:fix-ci`, `review:triage`. A plugin named `groove` or `user` is refused. A
skill keeps its name once it is shared, since skills call it by that name: a new
domain is a new plugin, never a rename. The skills menu lists the team's enabled skills, under
their plugin, between the core ones and the user's own.

**Each team skill is enabled one by one.** Every enabled skill costs each session the words
that describe it, and fills the skills menu. A skill the user has not enabled is not offered to
the agent and not shown in the menu. A new skill in the repo starts off.

**Settings › Agent lists every skill, in three groups:**

- core (`groove`): each skill and what it does, always on — the app's own buttons send them;
- the user's own (`user`): each with a toggle, on when written, and a delete that asks first;
- shared, under each plugin: each with a toggle, off when it arrives.

Settings shows and switches; the agent writes a skill, as it does today.

**Groove passes only what is enabled.** A plugin directory offers every skill it holds, so the
agent is not given the copy: for each shared plugin with an enabled skill, Groove builds a
plugin of its own beside the core one, with that plugin's name and only its enabled skills,
linked from the copy.

**A namespace never overrides another.** A team skill and a user skill can have the same name;
each is reached by its own namespace.

**A skill is shared through the repo, not from Settings.** A user who wants one of theirs shared
adds the repo to a session and lands the skill as an MR, like any other change.

## Knowledge

**A fact worth sharing is promoted, not copied whole.** The agent's own memory stays the
user's: what it knows of the user and how they work is never shared. A fact about the work — a
system, a repo, a tool, a trap — can be promoted to `knowledge/`, through the same task and MR
as a skill. `groove:promote-fact` checks the fact against its source first, then opens that
MR. The user asks for it in the chat; the skills menu does not offer it.

**Every fact says where it comes from and when.** A fact carries the date it was written and
the commit, file or ticket it was read from, so a reader can check it before acting on it. A
fact nobody can check is not promoted.

**The agent reads the facts like its memory.** The core prompt names `knowledge/` and its
index when the copy holds one; the agent reads it when the user asks or when it judges it
useful, opens the facts that look relevant, and checks one before it relies on it.

## Not in it

- No shared memory as a whole: only facts promoted one by one.
