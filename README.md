<div align="center">

<img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=22&duration=2800&pause=900&color=6AD3FF&center=true&vCenter=true&width=700&lines=The+fuck+you+trying+to+find+here%3F;this-is-not-a-dev.+(it+is.);Full-stack+AI+%C2%B7+Web3+%C2%B7+Blockchain+%C2%B7+Rust+%C2%B7+Founder+%40+Indie+Hub" alt="intro" />

<sub><code>formerly @Drago-03</code> &nbsp;·&nbsp; <img src="https://komarev.com/ghpvc/?username=this-is-not-a-dev&style=flat-square&color=6AD3FF&label=profile+views" alt="profile views" /> &nbsp;·&nbsp; <a href="./src"><img src="https://img.shields.io/badge/profile_built_with-Rust_🦀-dea584?style=flat-square&logo=rust&logoColor=white" alt="built with Rust" /></a></sub>

<br><br>

<h3><code>mantej@github ~ $ ./contributions.sh</code></h3>

<img src="./contrib-heatmap.svg" width="860" alt="contribution heatmap" />

<br><br>

<h3><code>mantej@github ~ $ whoami</code></h3>

<table>
<tr>
<td valign="top"><img src="./avi-ascii.svg" width="370" alt="colour ASCII: arms wide on a ride, red helmet, Himalayan peaks" /></td>
<td valign="top"><img src="./info-card.svg" width="490" alt="neofetch info card" /></td>
</tr>
</table>

</div>

<br>

<h3 align="center"><code>mantej@github ~ $ cat src/me.rs</code></h3>

```rust
type List = &'static [&'static str];

pub struct Education { background: &'static str, current_pursuit: &'static str }
pub struct Passions { technical: List, automotive: List, personal: List }

pub struct Mantej {
    pronouns: [&'static str; 2],
    location: &'static str,
    title: &'static str,
    founder_of: &'static str,
    education: Education,
    languages: List,
    current_focus: List,
    passions: Passions,
    garage: List,
}

impl Mantej {
    pub const fn new() -> Self {
        Self {
            pronouns: ["He", "Him"],
            location: "India",
            title: "Full Stack Blockchain & AI Developer",
            founder_of: "Indie Hub",
            education: Education {
                background: "Dropped out Automobile Engineer",
                current_pursuit: "Self-taught Blockchain and AI Developer and learning cybersecurity tools",
            },
            languages: &["Python", "Rust", "TypeScript", "JavaScript", "Solidity", "C++", "Java", "SQL"],
            current_focus: &[
                "RAG Systems", "GenAI Projects", "Agentic AI Projects", "Blockchain Based Projects",
                "Backend Services Development", "Cybersecurity Tools", "Rust Tooling",
            ],
            passions: Passions {
                technical: &[
                    "RAG Systems", "Agentic AI", "Generative AI", "Machine Learning", "Linux",
                    "System Architecture", "Cloud Computing", "Internet of Things", "Web3 & Blockchain", "Rust",
                ],
                automotive: &["Racing", "Car Mechanics", "New Technologies", "Modifications"],
                personal: &["Travel", "Technical Writing", "Problem Solving", "Documentations"],
            },
            garage: &[
                "Track Marshal @ Buddh International Circuit (2023 – now)",
                "Toyota ECUs, sensors & diagnostics @ Galaxy Toyota",
                "Handmade bike frames, custom mods & classic restorations @ DSP Modifications",
                "Regional ops for hybrid & motorsport engineers @ ISIEINDIA",
            ],
        }
    }

    pub fn get_fun_fact(&self) -> &str { "I can talk about cars and code all day!" }

    pub fn daily_routine(&self) -> impl Iterator<Item = &str> {
        ["Code", "Debug", "Coffee", "Sleep", "Repeat"].into_iter().cycle()
    }
}

// Creating Mantej instance
let me = Mantej::new();
```

<h3 align="center"><code>mantej@github ~ $ cat about.md</code></h3>

I'm a full-stack **Blockchain & AI developer** and the founder of **Indie Hub**, where I build intelligent systems that turn hard problems into shipped products. My work lives at the intersection of **AI, Web3, and clean engineering** — RAG-based document assistants, AI model marketplaces, creative studios, and the backend architectures that hold them together.

**At Indie Hub and beyond, here's what I've been building:**

| Project | What it is |
| :--- | :--- |
| **MADHAVA AI** | India's foundational Creative-Art LLM & frontier models |
| **MADHAVA Coder CLI** | Agentic coding tool |
| **Shiplabs** | Pathshala Coach — our AI learning/coaching product |
| **MERAKI** | AI creative studio — craft & own stories, comics, poetry on-chain |
| **Indie Torrent** | A blockchain-native, home-brewed P2P file network |
| **Friday** | Your autonomous AI companion for macOS |
| **Neural-Nexus** | AI model marketplace w/ Web3 ownership transfer |
| **Luna-MCP-Services** | Punch AI Hackathon solution |
| **IndieGo** | AI Discord bot for developers |
| **Prastut-AI** | Multi-modal attendance & surveillance (computer vision) |
| **ProjectAtlas** | Enterprise analytics & navigation for VS Code (built during my diploma) |

I work fluently across **Python, Rust, Flask, REST APIs, Next.js and database design**, and go deep on **Retrieval-Augmented Generation and NLP** to bring intelligent automation into document-heavy and legal domains. Hands-on with **Microsoft Security Copilot, Azure AI Foundry, and GitHub Copilot**. 3× hackathon winner & 2× runner-up across 20+ national and 10+ global hackathons, with 10+ Top-10 finishes.

Open source is where a lot of my energy goes — **LFX Mentee** with the Linux Foundation, project admin across **SWoC & GSSoC**, building and leading developer communities. There's an engineering side that predates the code too: I'm a **Track Marshal at Buddh International Circuit** and spent years on custom automotive builds, ECUs and sensors. Motorsport precision + software is why I think of myself as a bit of a polymath — I like building things that move, whether they're made of code or steel.

**Always building, always learning.** If you're working on something meaningful at the edge of AI, let's talk.

<sub>Diploma in CS (Thapar Institute) · B.Tech Automobile Engineering (Chandigarh University) · B.Tech CS (IKGPTU)</sub>

<br>

<h3 align="center"><code>mantej@github ~ $ cargo install --list</code> 🦀</h3>

<div align="center">

| Crate | What it does | |
| :--- | :--- | :---: |
| [**madhava-cli**](https://github.com/this-is-not-a-dev/madhava-cli) | Native terminal client for MADHAVA: streaming chat, `review`, `explain`, `commit` messages, `<think>` splitting | [![CI](https://github.com/this-is-not-a-dev/madhava-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/this-is-not-a-dev/madhava-cli/actions) |
| [**indie-torrent-core**](https://github.com/this-is-not-a-dev/indie-torrent-core) | P2P engine for Indie Torrent: SHA-256 pieces, Merkle roots, swarm downloads that survive lying peers | [![CI](https://github.com/this-is-not-a-dev/indie-torrent-core/actions/workflows/ci.yml/badge.svg)](https://github.com/this-is-not-a-dev/indie-torrent-core/actions) |
| [**gh-contrib**](https://github.com/this-is-not-a-dev/gh-contrib) | Any GitHub calendar as a terminal heatmap, JSON, or the animated SVG at the top of this page | [![CI](https://github.com/this-is-not-a-dev/gh-contrib/actions/workflows/ci.yml/badge.svg)](https://github.com/this-is-not-a-dev/gh-contrib/actions) |
| [**binscope**](https://github.com/this-is-not-a-dev/binscope) | Zero-dependency ELF + Mach-O (fat too) inspector: linked-library trees, sections with entropy, imports per library, checksec-style hardening flags | [![CI](https://github.com/this-is-not-a-dev/binscope/actions/workflows/ci.yml/badge.svg)](https://github.com/this-is-not-a-dev/binscope/actions) |
| [**profile-forge**](./src) | This README's generator: heatmap, blog feed, languages card, stack, race footer, ASCII portrait | ✅ |

</div>

<h3 align="center"><code>mantej@github ~ $ git log --career --oneline</code></h3>

| When | Where | Role |
| :--- | :--- | :--- |
| `2025 – now` | **Indie Hub** | Founder — MADHAVA LLMs, MERAKI, ShipLabs |
| `2025 – 2026` | **The Linux Foundation** | LFX Mentee · Open Source Contributor (CLI utilities, backend modules, FOSS compliance) |
| `2025 – 2026` | **Devnovate** | Senior Principal Software Engineer |
| `2025 – 2026` | **theDevArmy** | Backend Systems Developer |
| `2025 – 2026` | **HackwithIndia** | Chapter Supervisor · Community Partner Lead · Discord Team Lead |
| `2025 – 2026` | **SWoC · Elite Coders · GSSoC · Open Source Connect** | Project Administrator (Comicraft, Neural-Nexus) |
| `2025` | **IEEE** | Regional Technical Advisor |
| `2022` | **NIIT** | Summer Intern — Python, ML, OOP (rated *Excellent*) |

<h3 align="center"><code>mantej@github ~ $ cat ~/garage/achievements.md</code> 🏁</h3>

| When | Where | What |
| :--- | :--- | :--- |
| `2023 – now` | **Buddh International Circuit** | 🏎️ Track Marshal at India's premier F1-grade circuit — live safety, incident response, split-second calls |
| `2023 – 2025` | **ISIEINDIA · Charging Careers** | ⚡ Regional ops for the body training India's next hybrid & motorsport engineers |
| `2024` | **Galaxy Toyota** | 🔧 Workshop trainee — Toyota ECUs, sensors, diagnostic software, maintenance & repairs |
| `2022 – 2023` | **DSP Modifications** | 🛠️ Assistant Engineer — handmade bike frames, custom car mods, full repaints, classic restorations |
| — | **Chandigarh University** | 🎓 B.Tech Automobile Engineering |

<details>
<summary><b>📜 Certifications (Microsoft · Google Cloud · LinkedIn Learning)</b></summary>
<br>

| Issuer | Certification |
| :--- | :--- |
| Google Cloud | Professional Cloud Architect |
| Microsoft | Develop a RAG-based solution with your own data using Azure AI Foundry |
| Microsoft | Microsoft Security Copilot — core features |
| Microsoft | Fundamentals of Azure AI Services · AI Concepts · Machine Learning · Computer Vision |
| Microsoft | GitHub Copilot — unit tests · management & customization |
| Google Cloud | Build Real World AI Applications with Gemini and Imagen |
| Google Cloud | Prompt Design in Vertex AI · Encoder-Decoder Architecture |
| Google Cloud | Intro to LLMs · Generative AI · Responsible AI · Image Generation & Diffusion Models |
| Google | Bring AI to Work Workshop |
| LinkedIn Learning | Technology and Design |

<sub>Full list on <a href="https://www.mantej.in/certifications">mantej.in/certifications</a> · career history on <a href="https://www.linkedin.com/in/mantej-singh-arora/">LinkedIn</a></sub>

</details>

<br>

<h3 align="center"><code>mantej@github ~ $ ls ~/blog --latest</code></h3>

<!-- BLOG-POST-LIST:START -->
| 📅 | Post | ⏱ |
| :--- | :--- | :--- |
| `2025-11-18` | [The Silent Backdoor: How One Hacked IoT Device Owns Your Entire Network 🔓](https://www.mantej.in/blog/iot_lateral_movement_defense_guide) | 22 min read |
| `2025-09-13` | [Gemini Nano: The Browser AI That Actually Matters](https://www.mantej.in/blog/gemini-nano-banana-complete-guide) | 4 min read |
| `2025-08-20` | [Cipher AI Memory Layer: Revolutionary Architecture for Coding Agents](https://www.mantej.in/blog/cipher-ai-memory-layer-deep-dive) | 12 min read |
| `2025-08-08` | [GPT-5 for Developers: A Complete Practical Guide](https://www.mantej.in/blog/gpt-5-for-developers) | 24 min read |
| `2025-07-28` | [Git vs GitHub: The Complete Developer's Guide with Copilot & VS Code](https://www.mantej.in/blog/git-vs-github-copilot-vscode-guide) | 12 min read |
<!-- BLOG-POST-LIST:END -->

<p align="center">
<a href="./BLOG.md"><img src="https://img.shields.io/badge/All_posts-BLOG.md-6AD3FF?style=for-the-badge&logo=markdown&logoColor=white" alt="all posts" /></a>
<a href="https://www.mantej.in/blog"><img src="https://img.shields.io/badge/mantej.in-%2Fblog-6AD3FF?style=for-the-badge&logo=vercel&logoColor=white" alt="blog" /></a>
<a href="https://www.mantej.in/newsletter"><img src="https://img.shields.io/badge/Newsletter-Subscribe-39d353?style=for-the-badge&logo=substack&logoColor=white" alt="newsletter" /></a>
<a href="https://www.linkedin.com/in/mantej-singh-arora/"><img src="https://img.shields.io/badge/Also_on-LinkedIn-0A66C2?style=for-the-badge&logo=linkedin&logoColor=white" alt="LinkedIn" /></a>
</p>

<div align="center">

<h3><code>mantej@github ~ $ cat stack.txt</code></h3>

<img src="./stack.svg" width="860" alt="Tech stack" />

<br><br>

<img src="./langs.svg" width="860" alt="Top languages across my repos" />

<br>

<h3><code>mantej@github ~ $ ./achievements.sh</code></h3>

![Pair Extraordinaire](https://img.shields.io/badge/Pair_Extraordinaire-x3-39d353?style=for-the-badge)
![Pull Shark](https://img.shields.io/badge/Pull_Shark-x2-39d353?style=for-the-badge)
![Galaxy Brain](https://img.shields.io/badge/Galaxy_Brain-39d353?style=for-the-badge)
![Starstruck](https://img.shields.io/badge/Starstruck-39d353?style=for-the-badge)
![YOLO](https://img.shields.io/badge/YOLO-39d353?style=for-the-badge)
![Public Sponsor](https://img.shields.io/badge/Public_Sponsor-39d353?style=for-the-badge)
![Quickdraw](https://img.shields.io/badge/Quickdraw-39d353?style=for-the-badge)

<br><br>

<img src="https://github-readme-streak-stats.herokuapp.com/?user=this-is-not-a-dev&theme=tokyonight&hide_border=true&background=0d1117&ring=6AD3FF&fire=DC0000&currStreakLabel=6AD3FF" alt="streak stats" />

<br><br>

<img src="https://raw.githubusercontent.com/this-is-not-a-dev/this-is-not-a-dev/output/snake.svg" width="860" alt="snake eating my contribution graph" />

</div>

<details>
<summary><b>⏱ Coding metrics (WakaTime, auto-updated daily)</b></summary>
<br>

<!--START_SECTION:waka-->
![Code Time](http://img.shields.io/badge/Code%20Time-221%20hrs%2021%20mins-blue?style=flat)

![Lines of code](https://img.shields.io/badge/From%20Hello%20World%20I%27ve%20Written-58.07%20million%20lines%20of%20code-blue?style=flat)

**I'm an Early 🐤** 

```text
🌞 Morning                5271 commits        ███████████░░░░░░░░░░░░░░   43.63 % 
🌆 Daytime                3480 commits        ███████░░░░░░░░░░░░░░░░░░   28.81 % 
🌃 Evening                2213 commits        █████░░░░░░░░░░░░░░░░░░░░   18.32 % 
🌙 Night                  1116 commits        ██░░░░░░░░░░░░░░░░░░░░░░░   09.24 % 
```
📅 **I'm Most Productive on Sunday** 

```text
Monday                   1780 commits        ████░░░░░░░░░░░░░░░░░░░░░   14.74 % 
Tuesday                  929 commits         ██░░░░░░░░░░░░░░░░░░░░░░░   07.69 % 
Wednesday                1550 commits        ███░░░░░░░░░░░░░░░░░░░░░░   12.83 % 
Thursday                 830 commits         ██░░░░░░░░░░░░░░░░░░░░░░░   06.87 % 
Friday                   856 commits         ██░░░░░░░░░░░░░░░░░░░░░░░   07.09 % 
Saturday                 1179 commits        ██░░░░░░░░░░░░░░░░░░░░░░░   09.76 % 
Sunday                   4956 commits        ██████████░░░░░░░░░░░░░░░   41.03 % 
```

**Timeline**

![Lines of Code chart](https://raw.githubusercontent.com/this-is-not-a-dev/this-is-not-a-dev/main/assets/bar_graph.png)

 Last Updated on 22/07/2026 20:22:16 UTC
<!--END_SECTION:waka-->

</details>

<div align="center">

<h3><code>mantej@github ~ $ ./links.sh</code></h3>

**Fullstack Developer · AI Builder · Founder @ Indie Hub**

[![Portfolio](https://img.shields.io/badge/Portfolio-mantej.in-6AD3FF?style=for-the-badge&logo=vercel&logoColor=white)](https://www.mantej.in)
[![Indie Hub](https://img.shields.io/badge/Indie_Hub-indiehub.co.in-6AD3FF?style=for-the-badge&logo=googlechrome&logoColor=white)](https://www.indiehub.co.in)
[![LinkedIn](https://img.shields.io/badge/LinkedIn-0A66C2?style=for-the-badge&logo=linkedin&logoColor=white)](https://www.linkedin.com/in/mantej-singh-arora/)
[![X](https://img.shields.io/badge/X-000000?style=for-the-badge&logo=x&logoColor=white)](https://x.com/_gear_head_03_)
[![YouTube](https://img.shields.io/badge/YouTube-FF0000?style=for-the-badge&logo=youtube&logoColor=white)](https://youtube.com/@dragoo0)
[![Email](https://img.shields.io/badge/Email-contact@mantej.in-D14836?style=for-the-badge&logo=gmail&logoColor=white)](mailto:contact@mantej.in)

<br>

Want to contact? Here.<br>
OSS / personal: contact@mantej.in · mantejarora@gmail.com&nbsp;&nbsp;&nbsp;|&nbsp;&nbsp;&nbsp;Company: contact@indiehub.co.in

<br><br>

<img src="./race-footer.svg" width="860" alt="F1 cars racing to the finish line" />

<img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=18&duration=3500&pause=1000&color=6AD3FF&center=true&vCenter=true&width=600&lines=Always+building%2C+always+racing.+%F0%9F%8F%8E%EF%B8%8F;Let's+build+something+meaningful+at+the+edge+of+AI." alt="closing line" />

<sub><code>mantej@github ~ $ exit</code> &nbsp;·&nbsp; every SVG here is generated by <a href="./src">Rust</a> and refreshed by GitHub Actions</sub>

<br>

⚡ <i>Thanks for scrolling — now go ship something.</i>

</div>
