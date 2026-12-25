# Papers collected 2026-12-25: web, network, security or distributed systems, following the student's list of wishes
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Unveiling the Resilience of LLM-Enhanced Search Engines against Black-Hat SEO Manipulation](https://www.liumx.net/publications/WWW26-LLMSEO.pdf)

Pei Chen, Geng Hong, Xinyi Wu, Mengying Wu, Zixuan Zhu, Mingxuan Liu, Baojun Liu, Mi Zhang, Min Yang, WWW, 2026

- The authors construct SEO-Bench from 1,000 real-world black-hat SEO websites and examine ten AI-powered search systems. Existing search pipelines block 99.78% of conventional SEO attacks in their evaluation, but remain vulnerable to manipulation specifically targeting generative search.
- leaves open: The study identifies weaknesses in existing search pipelines without establishing an end-to-end guarantee against manipulated evidence.
- quote: “LLMSEs exhibit strong resilience to black-hat SEO attacks, achieving the cumulative blocking rate of 99.78%.”

## [When Optimization Becomes Manipulation: Defending Generative Search against Malicious Generative Engine Optimization](https://arxiv.org/pdf/2609.02964)

Haozhang Li, Yangguang Shao, Xinjie Lin, Zhong Guan, Mi Zhou, Junzheng Shi, arXiv, 2026

- GEO Defender combines a defensive document reranker with generation-time guidance to reduce the influence of strategically optimized webpages. Across five language models, it reduces average attack success from 50.32% to 6.20% while retaining 94.12% of benign evidence use relative to clean-reference answers.
- leaves open: The benchmark results do not establish a formal security guarantee or demonstrate resistance to coordinated manipulation across independently appearing websites.
- quote: “Relative to Non-Defense, it reduces the average ASR from 50.32% to 6.20% and ASI from 35.95% to 3.89%.”

## [GEO-Flag: Detecting and Measuring GEO-Optimized Web Content](https://arxiv.org/pdf/2608.16824v2)

Junjie Chu, Ye Leng, Mingjie Li, Yun Shen, Xinyue Shen, Yang Zhang, arXiv, 2026

- The authors distinguish content optimized for generative search from ordinary AI-generated writing and construct a benchmark containing 3,200 content instances. Their paired training method improves ModernBERT's F1 from 0.862 to 0.944, and their detector flags 8.90% of 10,095 available real-world webpages.
- leaves open: Detection of search optimization does not establish malicious intent or factual inaccuracy, and the real-world prevalence estimates lack ground-truth labels.
- quote: “Although the strongest baseline achieves an aggregate F1 of 0.880, method-level and authorship-conditioned evaluations reveal substantial weaknesses and potential reliance on authorship-related shortcuts.”

## [Claim-Gated Source-Risk Auditing for Generative Search](https://arxiv.org/pdf/2609.29145v2)

Kainan Zhou, Chuhong Xu, Gangzhen Qian, Zhaoyi Li, arXiv, 2026

- The paper introduces an executable specification that distinguishes factual citation support from undisclosed relationships between publishers and the subjects of recommendations. Its checker reproduces all 81 combinations of four three-valued predicates and rejects 192 malformed records.
- leaves open: It verifies finite specification conformance rather than automatically discovering publisher relationships or demonstrating improved search results on real-world data.
- quote: “These are finite contract-conformance results, not detector accuracy or evidence of improved user outcomes.”

## [How Generative AI Disrupts Search: An Empirical Study of Google Search, Gemini, and AI Overviews](https://web.njit.edu/~borcea/papers/acm-sigir26.pdf)

Riley Grossman, Songjiang Liu, Michael K. Chen, Mike Smith, Cristian Borcea, Yi Chen, SIGIR, 2026

- Using 11,500 real-user queries, the authors find substantial differences between conventional Google Search and its generative search products. Generative search favors different publishers, exhibits weaker query consistency, and is less likely to surface websites that block Google's AI crawler.
- leaves open: The evaluation is restricted to Google's ecosystem and a particular measurement period, without implementing a corrective retrieval mechanism.
- quote: “Second, we show that the retrieved sources are substantially different for each search engine (<0.2 average Jaccard similarity).”

## [What Drives AI Citations? Content, Retrieval and Model Knowledge in Generative Engine Optimization (GEO)](https://arxiv.org/pdf/2610.15033)

Mahe Chen, Nick Koudas, arXiv, 2026

- An analysis of 158,099 answers and 468,037 citations finds that retrieval behavior explains substantially more within-website citation variation than webpage properties. Controlled experiments also indicate that prior model knowledge influences commercial recommendations independently of retrieved evidence.
- leaves open: The observational analysis cannot establish all causal effects of webpage properties and does not implement a mechanism requiring recommendations to be grounded in independent evidence.
- quote: “Pages are thus cited when searched; brands are also named when remembered.”

## [Answer Bubbles: Information Exposure in AI-Mediated Search](https://aclanthology.org/2026.findings-emnlp.8.pdf)

Michelle Huang, Agam Goyal, Koustuv Saha, Eshwar Chandrasekharan, Findings of EMNLP, 2026

- An audit of 11,000 queries across five search and language-model systems reveals systematic differences in source selection and representation. Generative search can reduce linguistic expressions of uncertainty by up to 60% while preserving confident language.
- leaves open: The audit covers a limited temporal and geographic setting and does not provide an enforcement mechanism for source diversity or uncertainty preservation.
- quote: “We find that generative search systems exhibit significant source-selection biases in their citations, favoring certain sources over others.”

## [Assessing Web Search Credibility and Response Groundedness in Chat Assistants](https://aclanthology.org/2026.eacl-long.115.pdf)

Ivan Vykopal, Matúš Pikuliak, Simon Ostermann, Marián Šimko, EACL, 2026

- The authors evaluate four web-enabled assistants using 100 claims across five misinformation-prone topics. They demonstrate that answers can be supported by their citations while still relying on unreliable information sources, making citation groundedness alone insufficient for establishing credibility.
- leaves open: The experiments primarily cover persistent misinformation claims using English-language prompts and do not evaluate an active defense against emerging misinformation campaigns.
- quote: “Our findings reveal differences between the assistants, with Perplexity achieving the highest source credibility, whereas GPT-4o exhibits elevated citation of non-credible sources on sensitive topics.”
