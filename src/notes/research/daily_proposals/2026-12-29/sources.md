# Papers collected 2026-12-29: verified systems: async runtimes, distributed systems and shared documents on running code, the Rust standard library and unsafe code, and whether a spec says what people meant
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [CenRL: A Framework for Performing Intelligent Censorship Measurements](https://ramakrishnansr.com/assets/cenrl.pdf)

Hieu Le, Armin Huremagic, Kevin Wang, Roya Ensafi, Ram Sundara Raman, IEEE Symposium on Security and Privacy, 2026

- Uses multi-armed bandit algorithms to adaptively select websites for censorship measurements under limited resources. Its real-world evaluation discovers 2.75 times as many blocked websites on average as conventional Hyperquack measurements.
- leaves open: Jointly optimizing website selection, measurement vantage points, and network protocol selection remains future work.
- quote: “On average, across all vantage points, CenRL Hyperquack uncovers 2.75x more blocked websites.”

## [Gaps in the Record: On the Observability and Documentation of Internet Shutdowns](https://www.petsymposium.org/foci/2026/foci-2026-0015.pdf)

Simon Cheek, Zachary S. Bischof, Amanda Meng, Alberto Dainotti, Free and Open Communications on the Internet (FOCI), 2026

- Examines 73 reported nationwide Internet shutdowns absent from the Internet Outage Detection and Analysis project's documented event list. Identifies systematic measurement blind spots caused by application-specific restrictions, disruptions targeting particular networks, and armed conflicts.
- leaves open: Identifies opportunities to incorporate additional measurement signals but does not implement and validate an improved detection system.
- quote: “In our investigation we found that undocumented events are typically associated with armed conflict, shutdowns targeting specific ASes, and large-scale application layer blocking.”

## [Revelio: A Global Study of VoIP Blocking](https://www.usenix.org/system/files/usenixsecurity26-gupta.pdf)

Arjun Gupta, Roya Ensafi, Piyush Kumar, Devashish Gosain, USENIX Security, 2026

- Develops a remote measurement system for detecting censorship of voice and video communication services across 71 countries and 11 applications. Finds evidence of VoIP blocking in 19 countries, including situations where messaging remains available but calling fails.
- leaves open: Remote measurements depend on censorship behavior being observable from outside the affected network and therefore cannot establish complete coverage of user-facing restrictions.
- quote: “Our findings reveal evidence of VoIP blocking in 19 countries, primarily through targeted interference with the STUN traffic.”

## [Characterizing the Implementation of Censorship Policies in Chinese LLM Services](https://www.ndss-symposium.org/wp-content/uploads/2026-s1761-paper.pdf)

Anna Ablove, Shreyas Chandrashekaran, Xiao Qiang, Roya Ensafi, NDSS, 2026

- Characterizes explicit information filtering in five Chinese LLM services and distinguishes restrictions imposed during input processing, response generation, and search. Demonstrates that measuring model responses alone provides an incomplete picture of information accessibility.
- leaves open: Provides a snapshot of overt filtering rather than a longitudinal characterization that also accounts for model-internal alignment and implicit information suppression.
- quote: “Leveraging 80 carefully curated sensitive queries in three languages, our findings demonstrate highly consistent input blocking, in contrast to substantially less regular output blocking.”

## [Technical Analysis of the Geedge Networks Firewall Source Code Leak](https://www.usenix.org/system/files/usenixsecurity26-ablove.pdf)

Anna Ablove, Johnnie Walker, Ben Wolin, Niklas Niere, Felix Lange, Aaron Ortwein, Armin Huremagic, Richa Priyanka, Ali Zohaib, Jade Sheffey, Nico Heitmann, J. Alex Halderman, Juraj Somorovsky, Amir Houmansadr, Roya Ensafi, Mingshi Wu, Eric Wustrow, USENIX Security, 2026

- Reconstructs and analyzes a commercial censorship firewall using leaked source code. Reveals that multiple independent processing components can contribute to a single filtering decision, complicating black-box inference of censorship behavior.
- leaves open: Leaves comprehensive characterization of the leaked system and its correspondence with live censorship deployments incomplete.
- quote: “Our study is the first source code analysis of a commercial DPI system—Geedge Networks’ TSG.”

## [Insights into an Iranian Internet Shutdown](https://www.petsymposium.org/foci/2026/foci-2026-0016.pdf)

Anonymous, Niklas Niere, Felix Graf Lange, Juraj Somorovsky, Free and Open Communications on the Internet (FOCI), 2026

- Uses measurements collected around Iran's June 2025 Internet shutdown to demonstrate that shutdowns can involve successive protocol-specific restrictions rather than a single connectivity failure. Establishes an empirical motivation for investigating early-warning systems.
- leaves open: Measurements originate from a single Iranian vantage point, and the proposed possibility of predicting future shutdowns remains unvalidated.
- quote: “Our measurements show that Iranian censorship changed before and after the shutdown, marking preparation and recovery periods.”

## [On Russia’s Early Introduction of QUIC SNI Censorship](https://www.petsymposium.org/foci/2026/foci-2026-0010.pdf)

Nico Heitmann, Niklas Niere, Felix Graf Lange, Juraj Somorovsky, Free and Open Communications on the Internet (FOCI), 2026

- Reconstructs Russia's transition from broad QUIC blocking to domain-specific restrictions using historical evidence and contemporary network measurements. Shows that a significant change in censorship technology remained largely unnoticed by researchers for three years.
- leaves open: The retrospective, country-specific methodology does not provide a general automated system for discovering newly introduced censorship mechanisms.
- quote: “We identify that Russia switched from a broad block of all international QUIC traffic to SNI-dependent QUIC censorship between May 2022 and July 2023.”

## [Modeling and Detecting Internet Censorship Events](https://www.ndss-symposium.org/wp-content/uploads/2024-409-paper.pdf)

Elisa Tsai, Ram Sundara Raman, Atul Prakash, Roya Ensafi, NDSS, 2024

- An older but important baseline for automated censorship event discovery, CenDTect uses decision trees and unsupervised clustering to analyze more than 70 billion network measurements. Produces interpretable descriptions of blocking policies at national and individual network levels.
- leaves open: Cannot recover censorship events absent from the underlying measurement dataset, particularly short-lived restrictions and Internet blackouts.
- quote: “CenDTect misses certain types of events due to some inherent limitations of Censored Planet’s data collection.”
