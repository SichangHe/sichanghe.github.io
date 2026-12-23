# Papers collected 2026-12-23: web, network, security or distributed systems, following the student's list of wishes
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [LOKI: Proactively Discovering Online Scam Websites by Mining Toxic Search Queries](https://www.ndss-symposium.org/wp-content/uploads/2026-s184-paper.pdf)

Pujan Paudel, Gianluca Stringhini, NDSS, 2026

- LOKI learns to prioritize search queries that surface fraudulent websites, achieving a 20.58-fold improvement in discovery over existing baselines. Starting with 1,663 known scam websites, it discovers 52,493 previously unreported scams.
- leaves open: Its discovery mechanism cannot reach unindexed scam websites and leaves open the problem of protecting ordinary users' search results rather than optimizing scam discovery.
- quote: “Finally, we show that LOKI generalizes to previously-unseen scam categories, highlighting its utility in surfacing emerging threats.”

## [BlockMeNot: Automatic Selection of Domain and URL Blocking Granularity to Minimize Collateral Damage and Evasion](https://www.usenix.org/system/files/usenixsecurity26-ahmed.pdf)

Daud Ahmed, Srdjan Matic, Platon Kotzias, Emiliano Carlesi, Juan Caballero, USENIX Security, 2026

- BlockMeNot automatically selects whether malicious content should be blocked at the URL, subdomain, or apex-domain level. Its evaluation of 225,355 blocklist and threat-intelligence entries reveals widespread problems with existing blocking granularity.
- leaves open: For shared platforms such as GitHub, it recommends URL-level blocking but cannot determine the precise collection of accounts, repositories, or resources that should be blocked.
- quote: “Only 37.2% of blocklist entries are listed at the optimal granularity, 1.3% produce collateral damage, and 61.6% enable easy evasion.”

## [Indicator of Benignity: An Industry View of False Positive in Malicious Domain Detection and its Mitigation](https://www.ndss-symposium.org/wp-content/uploads/2026-f1869-paper.pdf)

Daiping Liu, Danyu Sun, Zhenhua Chen, Shu Wang, Zhou Li, NDSS, 2026

- The authors analyze six years of production false-positive reports and demonstrate that popularity-based domain allowlists are inadequate. Their IOBHunter system searches for trustworthy evidence of benignity and identifies 4,338 confirmed false positives during a two-month deployment.
- leaves open: Evidence of historical benignity does not guarantee current benignity, leaving unresolved how trust should expire or be revoked when domains change ownership or become compromised.
- quote: “Our evaluation using a dataset that contains verified FPs shows that IOBHunter can achieve 99.22% precision and 68.6% recall.”

## [PhishLang: A Real-Time, Fully Client-Side Phishing Detection Framework Using MobileBERT](https://www.ndss-symposium.org/wp-content/uploads/2026-s1037-paper.pdf)

Sayak Saha Roy, Shirin Nilizadeh, NDSS, 2026

- PhishLang implements lightweight phishing detection inside a Chromium browser extension using the contextual structure of webpage source code. A 3.5-month deployment identifies approximately 26,000 phishing URLs while demonstrating the feasibility of local inference.
- leaves open: Its empirical classification guarantees do not establish reliable detection across arbitrary future campaigns or previously unseen webpage distributions.
- quote: “On the other hand, the browser extension outperformed several anti-phishing tools, detecting over 91% of the threats during zero-day.”

## [SoK: PHILTER: Uncovering Security and Functional Gaps in AI-based Phishing Website Detection Literature via an LLM-based Reasoning Framework](https://www.usenix.org/system/files/usenixsecurity26-alam.pdf)

Mahbub Alam, Muhammad Lutfor Rahman, Sonjoy Kumar Paul, Amy W. Hays, Aftab Hussain, Md Imanul Huq, Nitesh Saxena, USENIX Security, 2026

- PHILTER evaluates 55 academic phishing detection approaches against seven functionality and security requirements. It finds substantial gaps in benign-page diversity, adaptability, privacy preservation, interpretability, and coverage of different phishing tactics.
- leaves open: Its qualitative assessments depend on evidence reported in existing publications rather than independently reproducing and testing every detector.
- quote: “No study fulfills all functionality and security requirements.”

## [From Reports to Insights: Challenges and Opportunities in Citizen-Driven Malicious Website Datasets](https://www.ndss-symposium.org/wp-content/uploads/madweb2026-33.pdf)

Daan Vansteenhuyse, Hadji Musaev, Lieven Desmet, NDSS MADWeb Workshop, 2026

- Analysis of unfiltered reports from a Belgian anti-fraud initiative reveals regional scam patterns and substantial disagreement between user suspicion and actual maliciousness. Topic modeling provides a mechanism for examining campaign evolution over time.
- leaves open: The absence of reporter identities prevents reliable estimation of independent corroboration and makes the analysis susceptible to disproportionate contributions from particularly active reporters.
- quote: “Using BERTopic to extend the manual analysis, we show how it can be used to study the evolution of campaigns over time.”

## [SCAMMAGNIFIER: Piercing the Veil of Fraudulent Shopping Website Campaigns](https://www.ndss-symposium.org/wp-content/uploads/2025-763-paper.pdf)

Marzieh Bitaab, Alireza Karimi, Zhuoer Lyu, Adam Oest, Dhruv Kuchhal, Muhammad Saad, Gail-Joon Ahn, Ruoyu Wang, Tiffany Bao, Yan Shoshitaishvili, Adam Doupé, NDSS, 2025

- An important earlier baseline for campaign-level scam detection, SCAMMAGNIFIER analyzes 1,155,237 shopping domains and identifies 46,746 fraudulent websites. Its merchant-identity-based approach connects otherwise distinct scam websites, improving detection from 59.30% to 76.74% in its browser-extension experiment.
- leaves open: Its visibility into merchant relationships is constrained by payment-processor coverage and privileged industry collaborations, leaving open a broadly deployable alternative based entirely on public evidence.
- quote: “The collaborative investigations with one of major financial institutions also confirmed our findings and provided additional insights, linking 14,394 domains to these fraudulent merchants.”
