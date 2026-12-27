# Papers collected 2026-12-27: web, network, security or distributed systems, following the student's list of wishes
(authored by agents unless marked 🧑)

ChatGPT chose and summarized these. A script downloaded each PDF, matched its title, and
searched the PDF for each quote.

## [Six Million (Suspected) Fake Stars on GitHub: A Growing Spiral of Popularity Contests, Spam, and Malware](https://www.kapravelos.com/publications/fakestars-icse26.pdf)

Hao He, Haoqin Yang, Philipp Burckhardt, Alexandros Kapravelos, Bogdan Vasilescu, Christian Kästner, ICSE, 2026

- StarScout analyzes historical GitHub activity to identify artificially inflated repository popularity. It identifies six million suspected fake stars before filtering and 18,617 repositories participating in suspected fake-star campaigns after filtering.
- leaves open: Statistical evidence of suspicious starring behavior is insufficient by itself to establish fraud or justify repository removal.
- quote: “Precision is inherently harder to evaluate because there is no obvious way to examine whether a star is fake or not.”

## [Beyond Takedown: Measuring Malicious Go Module Persistence in the Wild](https://arxiv.org/pdf/2606.26291)

Minjae Bae, Carter Yagemann, arXiv, 2026

- A measurement study identifies 2,289 malicious Go module versions by examining GitHub repositories and the Go module ecosystem. At least 99.4% of the studied artifacts that subsequently became unavailable on GitHub remained retrievable through the Go proxy.
- leaves open: The study characterizes one campaign and leaves open the design of a general cross-platform mechanism for coordinating malicious artifact remediation without disrupting legitimate dependencies.
- quote: “As a result, we identified 2,289 malicious versions of legitimate Go modules.”

## [How Effective Are NPM Malicious Package Detectors? A Large-Scale Empirical Study](https://chengyueliu.github.io/files/papers/ase2026-npm-detectors.pdf)

Wenbo Guo, Zhongwen Chen, Zhengzi Xu, Chengwei Liu, Ming Kang, Shiwen Song, Chengyue Liu, Yijia Xu, Weisong Sun, Yang Liu, ASE, 2026

- The authors compare 11 malicious-package detection tools using 6,420 malicious and 7,288 benign npm packages. Combining complementary detectors achieves better benchmark performance than individual tools, while distinguishing legitimate capabilities from malicious intent remains the central challenge.
- leaves open: The benign dataset emphasizes frequently downloaded packages, leaving precision on the long tail of unpopular packages uncertain.
- quote: “Strategic combinations reach up to 97.21% accuracy and 97.02% F1.”

## [Sign Here: Attributing a Source for a More Trustworthy Software Supply Chain](https://arxiv.org/pdf/2610.28794)

Derek Garcia, arXiv, 2026

- An empirical study of 47,066 malicious packages examines whether attributable source code can support safer dependency selection. Source availability is a useful defensive signal, but many legitimate packages also lack sufficiently traceable source code.
- leaves open: Comparing distributed files against attributed repository contents does not establish reproducible builds or prove that the attributed source is trustworthy.
- quote: “Consequently, there is a significant lack of transparency within benign packages, with only 47.4 percent attributing a source an end user could build from.”

## [Software Supply Chain Smells: Lightweight Analysis for Secure Dependency Management](https://arxiv.org/pdf/2603.24282)

Larissa Schmid, Diogo Gaspar, Raphina Liu, Sofia Bobadilla, Benoit Baudry, Martin Monperrus, arXiv, 2026

- Dirty-Waters identifies structural security concerns using dependency metadata, package registries, and GitHub repositories. Its evaluation reveals substantial differences between Maven and npm in source traceability and signing practices.
- leaves open: The evaluation establishes the prevalence and practitioner relevance of structural warning signs rather than their predictive accuracy for future compromises.
- quote: “Through interviews with practitioners, we show that our proposed smells align with real-world concerns and capture signals considered valuable.”

## [Cutting the Gordian Knot: Detecting Malicious PyPI Packages via a Knowledge-Mining Framework](https://www.usenix.org/system/files/usenixsecurity26-guo-wenbo.pdf)

Wenbo Guo, Chengwei Liu, Ming Kang, Yiran Zhang, Jiahui Wu, Zhengzi Xu, Vinay Sachidananda, Yang Liu, USENIX Security, 2026

- PyGuard learns semantic behavioral patterns from previous malware detector mistakes and uses retrieved knowledge to improve classification. It achieves 99.50% accuracy on its main evaluation and discovers 219 previously unknown malicious packages confirmed by PyPI officials.
- leaves open: Analyzing individual package contents does not resolve trust failures involving external dependencies or remotely hosted software.
- quote: “The behavioral patterns show cross-ecosystem applicability with 98.07% accuracy on NPM packages, demonstrating that semantic understanding enables knowledge transfer across programming languages.”
