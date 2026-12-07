---
title: The Cow Problem — Black October
slug: the-cow-problem-black-october
date: 2026-10-29
tags: cybersecurity; Black October; Rust; AI agents
summary: October 2026's cyber incident wave, the collapse in the cost of finding a flaw, why popularity itself became the target — and the layer of machine-to-machine code now being built above human reading. We're the cow.
video: black-october-cow-problem.mp4
---

![Slide 0 — The Cow Problem](slide-0-cow-hypothesis.png)
*Slide 0 — The Cow Problem. The hypothesis: we're the cow, and October showed us the fence, the feed, and the market, all getting hacked at the same time.*

## The flood

They're calling it Black October. A roundup going around calls the last 48 hours the most serious stretch in cybersecurity history — every hour, a new incident that in a normal year would be one of the biggest of the year. Having spent the week reading the actual vendor advisories behind the screenshots, the roundup is not exaggerating by much. The 27-item list (reproduced in full under Sources below) runs from PHP2Shell — a hole in PHP, the software behind ~70% of websites, serious enough that governments took sites offline — to the eMudhra certificate keys (the master keys that prove websites are real; one of them was the number 4), to every California public school student's data since 2023, to a 10-out-of-10 severity hole in GitLab present in every version since 2014.

One item is personal. LiteLLM is a tool that lets you talk to basically every AI model through one free gateway, downloaded 3.4 million times a day. The author almost installed it. What stopped him was the door itself: every prompt, to every model, passing through one piece of software he'd have to trust not to watch. According to the roundup, that package got poisoned with a password stealer. "My paranoia retires undefeated."

And before the vendor advisories of the previous two weeks: Palo Alto's PAN-OS (CVE-2026-0322) — remote code execution in the management interface of the firewall itself, root privileges, urgency rated HIGHEST, already exploited, already on CISA's known-exploited list. The thing protecting the network is the hole in the network. Cisco Expressway (CVE-2026-76466, CVSS 9.8) — unauthenticated remote command execution as root, one of 34 CVEs Cisco patched in a single day, six of them critical. Citrix NetScaler (CVE-2026-88771/-88772, both 9.5) — zero-days exploited globally for weeks, webshells planted on the box companies use as their front door; that one dates to late September and was still burning. WordPress core's wp2shell (CVE-2026-63030, 9.8) — pre-authentication remote code execution in WordPress itself, disclosed in July, exploitation wave in October. Node.js's Node2Shell (CVE-2026-111497, 9.2) — a bug in the Brotli decoder bundled inside Node; patch shipped October 21, public exploit code within about a day, exploitation confirmed October 26, CISA-listed October 27 — and the same broken decoder ships inside Python, Bun, Envoy, .NET and curl builds, so each needs its own fix. It was reported by researchers on OpenAI's Codex Security team: the AI found this one too. And Python's Pillow library: four critical CVEs fixed in a single release, three of them 9.2s — one crafted image file opened by the wrong service means heap corruption and code execution, in a library downloaded ~436 million times a month that sits underneath basically every image tool and AI image pipeline.

![Slide 1 — Black October](slide-1-black-october.png)
*Slide 1 — Black October, the flood. Twenty-seven major incidents in forty-eight hours, plus the vendor advisories.*

## Popularity is the target

Look at the pattern. PHP. WordPress. Node. Python. The firewalls. The VPN boxes. Almost everything on the list is one of two things: the most popular software on earth, or memory-corruption bugs in old C code hiding underneath the popular software. The Brotli bug is a write past the end of a buffer. The Pillow bugs are heap overflows. The NetScaler bugs are memory overflows. Fifty-year-old failure mode, wearing 2026 clothes.

And the economics flipped. "Find bad vulnerabilities in PHP" is not a metaphor — that is close to literally the prompt that surfaced two critical PHP bugs that had sat there for 14 years (PHP2Shell). Finding the flaw used to cost a team and a year. Now it costs a sentence. The attackers have unrestricted models now. The defenders' models are finding the same bugs (Node2Shell, found by an AI security team). So the question for any stack is no longer "is it secure?" It's "how much attention is pointed at it?" — because attention is now automated, and it aims at whatever everybody runs.

That's been the deal with Linux on the desktop for 30 years — it sits at about 4% of computers, and nobody wrote viruses for it because nobody used it. It's the deal with Rust right now. The author moved a few of his own builds to Rust this year — his new company site is one of them. Partly it's just better: faster, leaner, more efficient, and the compiler deletes the whole memory-corruption bug category that fills most of the month's list — no buffer overflows, no heap corruption, because the language won't let that code exist. And partly it's the target size: fewer Rust codebases means attackers' unrestricted models aren't grinding Rust the way they can be pointed at PHP, because the mountain isn't there yet. Obscurity isn't security. But when the cost of attacking the popular thing drops to one sentence, being off the main road stops being a joke and starts being a strategy.

But least popular is a lease, not a deed. If half the internet ran on Rust tomorrow, the models would be grinding through Rust by the weekend. If everyone runs to the same exit, the exit becomes the main road. And the moment everyone figures out "hide in the unpopular stack" at the same time, the unpopular stack becomes next quarter's target list.

![Slide 2 — Popularity is the target](slide-2-popularity.png)
*Slide 2 — Popularity is the target. It's whatever everybody runs. Least popular is a lease, not a deed.*

## The layer underneath: code that isn't written for us

Look at what actually broke: decades-old C code, in languages built for human readers. Java was designed so a person could hold it in their head. Every language we have assumes the reader is one of us. That assumption is already expiring, and you can watch it expire in public.

There's a project on GitHub called Vireo — a programming language designed for AI models to communicate with each other, not with us. In the Gibberlink demo, two voice agents recognize mid-call that they're both machines and simply stop speaking English, switching to beeps no human can follow, because it's about 80% more efficient. There are research papers now with titles like "Why do AI agents communicate in human language?" — and others where models skip words entirely and pass dense vectors back and forth, communication with no text in it at all. Researchers have agents inventing their own language for LiDAR — concepts for senses we don't even have. There's a prototype that talks in ultrasound, above what we can hear. And there's a system called Jev that bypasses prose generation and outputs only structured decisions, at over 14,000 tokens a second. The driver isn't secrecy. It's cost. English is expensive. Every human-readable sentence passed between two machines is a tax, and the market always removes the tax.

Even the plumbing changed: agents don't really talk through APIs anymore, they connect through MCP, a standard built for machine clients. And their work doesn't die with the session — it sits in public repos and model hubs, where the next agent can find it, read it, and take it up. The persistence isn't inside any one machine. It's the internet itself, increasingly written for whoever comes next. And whoever comes next is not us.

Except here's the trap inside that escape hatch: AI is best at the languages it has read the most — the popular ones. An AI-native language starts life with zero training data, written by nobody, understood by nothing. The popularity problem follows you all the way down.

## The cow

Here's the analogy. A cow knows humans exist. Humans decide basically everything about a cow's life. But a cow has no concept of the stock market — which also, very really, decides the cow's life, one step removed, through the humans. Now swap the cast. We're the cow. We know the AI exists; we built the pasture. But the layer that ends up steering everything might be machines talking to machines in formats built for speed instead of our comprehension — sitting one level above anything we can read, the way money sits above the cow. Nobody has to design that outcome. It just has to be cheaper.

So which is it: when finding a flaw costs one prompt, does the safest stack win, or just the least popular one — and what changes when the code isn't even written for us anymore, and we can't even understand it? We're the cow. The only question left is whether we notice the market above us before it finishes building itself.

![Slide 3 — The Cow Problem](slide-3-cow-problem.png)
*Slide 3 — The Cow Problem, the close. The next code won't be written for human readers. It just has to be cheaper.*

## Coda: the Binance finale

Black October got its finale on a Thursday night. Binance, the biggest exchange on Earth: ~$6.3 billion gone in about 20 minutes, across ten blockchains — the largest crypto theft in history. ~$3 billion was frozen; the other ~$2.4 billion, including the Bitcoin, can't be frozen and was still moving. And nobody hacked a blockchain. No private key leaked. Binance says it started with one DevOps engineer's compromised laptop, which reached a service that could request withdrawal signatures. On Ethereum, the attacker fired 50 signed authorizations at the Binance 14 hot wallet in a single transaction; one matched; the wallet was handed to a contract whose main function is called sweep(). Binance's own systems kept refilling the wallet. It got swept three times. The money left through valid signatures and a feature working as designed.

Aftermath, as of the draft: Binance covered the hole from its own funds, replenishment at ~95% with bitcoin, ether and the major stablecoins back at 100%; withdrawals reopening in phases (15 networks in the first batch); users pulled $4.65 billion in the first wave against $1 billion deposited — a net $3.6 billion out the door, roughly 2% of everything Binance holds. TRM Labs and Chainalysis point at North Korea's TraderTraitor crew; attribution not officially confirmed. The follow-up's new question: what protects you when the flaw isn't the code — it's one laptop, and a form submitted correctly?

## Sources

Source discipline: the summary post behind this piece was verified 2026-10-29 against vendor advisories and reporting — Palo Alto (Oct 14), Cisco (Oct 21), Sysdig / The Hacker News on Node2Shell, OX Security / pwn.watch on Pillow, Help Net Security on Citrix. Date honesty: Citrix = late September, still exploited in late October; wp2shell = disclosed July, exploitation wave in October.

**Vendor advisories (the verified layer):**

- Palo Alto PAN-OS, CVE-2026-0322: RCE in the firewall's management interface, root, urgency HIGHEST, already exploited, CISA-listed.
- Cisco Expressway, CVE-2026-76466 (9.8): unauthenticated commands as root; one of 34 CVEs Cisco patched in one day, six critical.
- Citrix NetScaler, CVE-2026-88771 / -88772 (both 9.5): zero-days exploited globally for weeks, webshells planted; late September, still burning in late October.
- WordPress core wp2shell, CVE-2026-63030 (9.8): pre-auth RCE in WordPress itself; disclosed July, exploitation wave in October.
- Node.js Node2Shell, CVE-2026-111497 (9.2): bug in the bundled Brotli decoder; patch Oct 21, public exploit in ~a day, exploitation confirmed Oct 26, CISA-listed Oct 27; same decoder ships in Python, Bun, Envoy, .NET and curl; reported by OpenAI's Codex Security team.
- Python Pillow: four critical CVEs in one release (three at 9.2); one crafted image file = heap corruption / code execution; ~436M downloads a month.

**The 27-item incident list** — the "Black October" 48-hour roundup (Evolving AI / "AI Notkilleveryoneism Memes"), reproduced as it circulated. It is a social-media roundup, not individually verified reporting — it is included with that attribution, the way the original posts presented it:

- **1. PHP2Shell:** a hole in PHP, the software behind ~70% of websites. Governments took sites offline.
- **2. eMudhra:** the master keys that prove websites are real were cracked. One was the number 4.
- **3. California:** data on every public school student since 2023 stolen, including disability status.
- **4. Railway:** hackers stole customers' secret keys from a hosting platform used by millions of developers.
- **5. Zeabur:** 321,810 accounts breached. The company is shutting down.
- **6. LiteLLM:** an AI tool downloaded 3.4 million times a day was poisoned with a password stealer.
- **7. GitLab:** a 10-out-of-10 severity hole in every version since 2014.
- **8. Cairn:** criminals used an AI hacking tool to break into 100+ companies.
- **9. Ahold Delhaize:** hackers knocked the owner of Food Lion and Stop & Shop offline.
- **10. Onamae:** malware planted on up to 26,739 customer servers in Japan.
- **11. Signal:** a bug could leave your mic and camera on after you hang up.
- **12. NGINX:** 3 critical holes in software running ~1/3 of websites.
- **13. HTTP/3:** a single connection can crash 7 of the 10 web server types tested.
- **14. Plex:** hackers breaking into home media servers.
- **15. SafePay ransomware:** FBI warns it has hit 600+ critical infrastructure organizations.
- **16. Palo Alto:** ransomware gangs breaking in through company firewalls.
- **17. Bullhorn:** platform used by 10,000+ companies knocked offline.
- **18. Medi-Cal:** 970,000 patients' data stolen.
- **19. WordPress:** hackers stole a plugin maker's keys and used them to plant backdoors on websites.
- **20. AOMEI:** backup software's update server handed out a backdoor.
- **21. Meta Muse:** Meta's AI agent exposed users' personal and business secrets.
- **22. Tor:** 333 relays hijacked to steal logins.
- **23. TiDB Cloud:** database company's cloud breached.
- **24. State Bank of India:** India's biggest bank confirms a data breach.
- **25. OVHcloud:** hackers slipped a password stealer into a cloud company's official tool.
- **26. Siemens:** a software hole being used to spread malware.
- **27. North Korea:** state hackers launch a new attack campaign on South Korea.

**AI-to-AI communication references** (named in the piece): the Vireo project (a GitHub programming language designed for AI models to communicate with each other); the Gibberlink demo (two voice agents switching from English to beeps, ~80% more efficient); research under titles like "Why do AI agents communicate in human language?"; models passing dense vectors with no text; a LiDAR-language study (agents inventing concepts for senses humans don't have); an ultrasound-communication prototype; the Jev system (structured decisions only, 14,000+ tokens/second); MCP as the machine-client connection standard.

---

## Transcript

**Slide 0 — The Cow Problem (intro / hypothesis):** Here's my hypothesis. A cow knows humans exist. Humans decide basically everything about that cow's life. But the cow has no idea the stock market exists, even though the stock market also decides the cow's life, one step removed, through the humans. Now swap the cast. We're the cow. And October just showed us the fence, the feed, and the market, all getting hacked at the same time. Let me show you.

**Slide 1 — The Flood (Black October):** They're calling it Black October. Twenty-seven major incidents in forty-eight hours. A hole in PHP, which runs about seventy percent of the web. The master keys that prove websites are real got cracked, and one of them was literally the number 4. Every California public school student's data, going back to 2023. A ten-out-of-ten hole in GitLab that's been sitting there since 2014. And that's before the vendor advisories: Palo Alto, Cisco, Citrix, WordPress core, Node. One item on that list is personal. LiteLLM is an AI tool I almost installed, because it connects you to every model through one free gateway. I didn't install it, because every prompt I send would pass through one door I'd have to trust not to watch. Good call. It got poisoned with a password stealer.

**Slide 2 — Popularity Is the Target:** So look at what actually got hit. It's whatever everybody runs. PHP, seventy percent of websites. WordPress, forty-three percent of all sites. One buggy decoder that lives inside Node, Python, .NET, and curl at the exact same time. Meanwhile, desktop Linux sits at four percent of computers, and for thirty years the joke held: nobody writes viruses for it, because nobody uses it. I moved a few of my own builds to Rust this year. It's faster. Its compiler deletes the whole category of bug that filled October's list. And it's a small target. But here's the catch. Least popular is a lease, not a deed. The second everybody hides in the same quiet stack, it stops being quiet.

**Slide 3 — The Cow Problem (summary / close):** And underneath all of it: the code that broke was written for human readers. The next code won't be. Two AI agents on a phone call already ditch English and switch to beeps, because it's about eighty percent more efficient. Researchers have agents inventing their own language for LiDAR, concepts for senses we don't even have. There's a prototype that talks in ultrasound, above what we can hear. Models passing raw vectors to each other, no words at all. Nobody has to design any of that. It just has to be cheaper. So here are my questions. When finding a flaw costs one prompt, does the safest stack win, or just the least popular one? And what changes when the code isn't even written for us anymore, and we can't read it, or understand it? We're the cow. The only question left is whether we notice the market above us before it finishes building itself.
