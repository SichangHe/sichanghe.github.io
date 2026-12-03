# Unstructured Reading Notes

- Energy in Distributed LLM Training, Zhendong Zhang, NSL meeting
    - AI estimated to take O(100TWh/yr)
    - $P=ACV^2f+VI_{leak}(T)$
        - capacity $C$, frequency $f$
    - H200 idle 96W, slightly higher when blocked on networking
    - SM frequency vs energy per task is convex for some training
    - can slow down non-critical paths (EnvPipe, Perseus)
    - at fixed frequency, throughput has high correlation w/ energy
    - nvidia-smi takes 200ms to switch frequency, too slow
- Towards Mixed-Precision Accceleration of Light Matter Dynamics: Enabling HPC Co-Design for Quantum Material Discovery in the Exaflop Era, Taufeq Mohammed Razakh, PhD Defense
    - basis: Attosecond $10^{-18}s$ light-matter dynamics in 2023
    - Local Field Dynamics (LFD) for short period (GPU), Quantum eXcitation Molecular Dynamics (QXMD) for long period (CPU)
        - minimal data sharing
    - motivation: lower float/int precision for much more FLOPS for simulation
    - divide-conquer-recombine (DCR)
    - metamodel-space algebra (MSA): stuff stay in their own hardware
    - global-local self-consistent field (SCF) iteration
    - impl: MPI, OpenMP
    - able to use BF16 on GPU supercomputer
    - need to engineer what precision to use for deep learning models
- SafeDriveVLA, Qifei Liu, NSL meeting
    - current: route planner → behavior planner → motion planner
        - lack feedback about local conditions 
    - predict w/ world model, VLA choose mode + action
    - cautious mode: yield to local conditions
    - fallback mode: override requested behavior
    - strict mode: comply w/ requested behavior
    - JEPA world model co-trained w/ VLA
        - produce prediction in latent space only
- StreamBE: running best-effort work in the GPU's leftover resources,
    Huanchen Sun, NSL meeting
    - load from HBM to SM grouped inside GPC to compute
    - fully idle, e.g. waiting for other GPUs; vs some SM idle
        - but Nsight shows busy
    - temporal sharing: preempt?
        - some do small time chunks & no preemption
    - spacial sharing: some SM doing other stuff
    - want: high priority job feels nothing
    - shared work by column
    - keep table of done kernels in GPU RAM
    - work stealing across GPU
    - making model/ KV cache stealable requires RAM dup ⇒ bad
- Stragglers in distributed LLM training, Mahdi Alizadeh, NSL meeting
    - Simurg: distributed detection
    - lots of delay from software etc.
    - if cloud, harder to find tenant's straggler
        - prior work very slow and need lots of info
    - goal: use only NCCL timing, general, detect mild fault, low FPR
    - learn normal communication pattern
    - pass anomaly to localizer: propagated delay or local?
    - Hudhud: migrate whole host for efficiency
- Readable games on the move, Chunyu Xia, NSL meeting
    - text blur under low connectivity: unplayable
    - on the road, latency&jitter high ⇒ mainly turn-based games
    - region-of-interest (ROI) coding: video encoding spend more bytes on
        text
    - Unity render: world layer + UI tree
    - hard to extract UI code: entangled
    - pixel consistency: sniffer&streamer to identify UI parts
    - consistent timing: tag both data and frame and align them
    - agent act as beta tester
        - may get stuck in places
    - OCR result difference: 97%\~100% vs 44-50% for pixel streaming
    - subjective user study in car
- Narratives as a Fundamental Unit for
    Modeling the Online Information Ecosystem, Patrick Gerard, thesis proposal
    - \~7 social platform/month on average
    - but research usually focus on 1 platform
    - e.g. Springfield: rumor of Haitian eating cats on Facebook
        - spread to X and Tiktok to TV news
    - narrative persist regardless of content
        - convert to computational object
    - narrative is coherent account of what's happening
        - e.g. misinfo about hurricane Helene and FEMA response
        - semantic identity persist as form change
    - E.g.
        Russian blogs tying Ukrain to
        nazism exploded the same day the war started
        - attention differ, construct narratives dynamically
    - need clustering algorithm: open-ended, scalable, verifiable
    - Tiktok platform style cause encoder output to cluster, not on topic
    - solution: use decoder to recover human-interpretable narrative
        - online agglomerative clustering
        - later: DP-means, HNSW + Leiden + neighbor vote
        - decrease computational complexity
    - user profile on different platforms are separate
    - can compare engagement on different platform across user
        - discourse network: connect user across platform by
            similarity w/ TF-IDF
    - benchmark: established computational social science task
        - influence operation detection
        - ideological stance preditction
        - can do w/ much less data
    - proximity on discourse network predict they do what neighbors do
        - 2-6x higher adoption rate
    - most user stick to their platform, but
        0.33% users help migrate narrative across
        - predict when a narrative will appear on a platform
    - model cross-platform diffusion (spreading)
        - traditional: study platform pair, platform-centric
            - perform not much better than random: AUC 0.57
        - use user as node, not platform ⇒ unify
            - random forest to predict based on user connections
            - work well: AUC 0.87
    - information operation detection
        - e.g. tenet media, funded by Russia, influence election
        - do not look anomalous
        - but concentrate on narrow set of narrative (fingerprint)
    - good presentation: answer on the next slide when people have a question
    - people would endorse/spread false claim ALA agree w/ narrative
- Photoreal Worlds at Scale - From Capture to Generation, Haithem Turki,
    CS department lecture
    - need to use differentiable rendering (e.g.
        NeRF/3DGS) vs generative based on use case
    - SimULi: real-time camera + LiDAR reconstruction
        - resimulation for OEM review
        - NeRF way too slow bc ray casting + MLP eval
        - 3DGS does not handle distorted camera input
            - 3DGUT: use 7 sigma points instead
        - use elevation angle to rasterize LiDAR input
            - each bin has similar #rays
        - camera/LiDAR disagree
            - separately render, then fuse
        - faster rendering than competitors
        - can view in arbitrary viewpoint
            - hallucinate horribly for positions not filmed
    - ArtiFixer: 3D reconstruction enhancement
        - prior: Difix3D: frame-wise fixing via diffusion
        - use video model
            - usually flow-matching model
            - give rendering, camera info, opacity, reference image
        - using Gaussian noise as input and degraded image as
            condition gives semantic inconsistency
        - starting from degraded image as input cannot handle blocked scene
        - solution: hybrid: Gaussian noise only for blocked scene
        - use fixed-window attention s.t.
            can generate 100s instead of 10s of frames each time
        - slower than direct 3D rendering
        - GPU-costly to curate training scene data for model
            - may use faster feed-forward 3DGS in the future
    - Deja View: reuse transformer block for 3D geometry predictor
        - pass through same block in a loop
            - can adjust by changing #iterations
            - too many iterations: degrade
        - intuition: gradual attention focus
    - directions: combine advancements: quality, speed
    - agents can do lots of iteration w/ ok judgement
- Say the Same, Act Differently: Diagnosing and
    Steering Text—Action Divergence in Reasoning VLAs, Zihao Feng, NSL meeting
    - VLA: do not predict trajectory, assume model can reason&generalize
    - 10hz, 6.4s worth of waypoints
    - input from camera + prompt + its previous actions (ego history)
    - flow-matching decoder
    - human-readable text output ⇒ good for explainability&monitoring
        - keyword matching to detect attack
        - reasoning helps to achieve better action
    - text rationale explain >80% of action
    - but \~36% of the time, same rationale, different action
        - because text is discrete space, action from cross-attention
        - also called unfaithful reasoning and can be reduced by RL
    - text-neutral action subspace (TNAS)
        - can estimate from gradient from perturbation
        - use KL divergence on text
        - can change action a lot while not changing text
    - messing with camera input can cause different action ⇒ crash
    - same thing for VLA robotic arm
- Continuously Updated 3D Maps, Haodong Wang, NSL meeting
    - for 3DGS, if scene change
        - quality may drop a lot
        - may have large update lag: 200ms
    - one way: transformer to predict changes for intermediate frame
        - modify from key frame
    - one way: incorporate known structure info e.g. joint
    - open question: degrade when cameras disagree
        - no current tech, e.g. weighting, can handle this
    - open question: handle occlusion
- JavaScript Dead-Code Elimination via HTTP Range Requests (ThorJS),
    Ayush Pandey, NSL meeting
    - problem: lots of JS, bloat, screw developing regions
        - mean page load time 18s for some countries
        - dead code
    - use in-browser proxy with precomputed JS file range
        - on top of Muzeel, dead JS code elimination
        - fork Thorium
    - <10% top 1M sites don't support range requests
        - most servers can support tens to hundreds of ranges
    - large savings for JS file loading & page load time
- Collective Communication Algorithms, Arvin Ghavidel, NSL meeting
    - collective communication (CC): any scheme where
        multiple nodes communicate
    - collective algorithm: how node send/receive data
    - collective schedule: chunk-level protocol of when, how much, etc.
    - most people just use library
    - prominent 4: AllGather, AllReduce, AllToAll, ReduceScatter
    - AllReduce very core to ML training ⇒ now implemented in hardware
    - default may not work well bc no knowledge of network topology
        - NCCL uses ring AllGather for large message, tree for small
            - backfire when e.g.
                each node has multiple GPUs + direct 1-to-1 connected NICs
    - cannot escape contention w/ other process
    - new inference paper get most gain from latency gaps
        - latency larger than time to send some message
        - no overlap in some link
    - ⇒ do custom schedule
        - most large companies forked NCCL
        - MS-CCL, TE-CCL (SIGCOMM 2014)
    - CC harder than TE bc can do streaming copy (dup)
        - need many snapshots and take very long to run optimizer
            - OptCCL basically solves this: $10^3$s for 256 GPUs
        - unlike TE, can reuse schedule bc problem unchanged
            - except for MoE, unsolved
            - does not handle failure
        - can find waypoints where schedules would be optimal for a range of
            input
    - installing updates hard bc usually no central control plane for GPUs
    - direction: CC on OCS: need to decide topology + schedule
- DDB: Source-Level Interactive Debugging for Distributed Applications,
    Yibo Yan, NSL meeting
    - too many too dynamic GDB sessions
    - stack trace end at RPC boundary
        - piggyback IP/PID/ thread context on RPC
    - timeouts during interactive debugging
        - shim above LibC to fake time
- Emergent Algorithms in Foundation Models, Deqing Fu, Theory Lunch
    - motivation: what happens if AI become essentially oracle
        - understand how transformer learn & behave
    - in-context learning for linear regression
        - doing better recently than fine-tuned
    - experiment show layers converge like Newton's method steps
        - \~$O(\log\log{\frac{1}{\varepsilon}})$
        - widely hypothesized (wrong): gradient descent
    - train transformer to predict connectivity matrix from adjacency matrix
        - unable to do distance $>3^L$ for $L$ layers
        - if replace residual by concatenation, can do more
        - unable to generalize to OOD graphs
        - disentangle transformer into algorithm + heuristic channel
            - in 1-layer transformer, algorithm weights go up,
                heuristic up then down
            - within-capacity graph promote algorithm channel
            - out-of-capacity graph promote heuristic channel
                - actually hurt accuracy
        - if only train with within-capacity graph,
            better performance both ID and OOD
    - Fourier spectrum for numbers 0~999 embedding for
        pretrained LM all seem similar
        - many with frequency 2, 5, 10 due to base 10 representation
        - number-text correspondence is important
    - Fourier Number Encoding with (FoNE)
        - make it take few examples to learn additions
        - make high-precision float/ large number processing much better
- StreamEP: Straggler-Tolerant MoE Decoding without Communication Barriers,
    Shaoyu Wang, NSL meeting
    - motivation: expert parallelism (EP) straggler problem
    - batch per each MoE expert w/ micro queue
        - naive approach have scattered batches → low GPU utilization
        - predict main batch
            - analogy: making most people catching the shuttle bus
    - each GPU schedule a few sets of weights to compute
    - little throughput loss when small portion of network packets drop
- Wave: Leveraging Architecture Observation for
    Privacy-Preserving Model Oversight, Haoxuan Xu, NSL meeting
    - measure what model is run only using microarchitectural side channel
    - e.g. is Modal-aaS service using smaller model
        - w/o knowing model structure/ user data
    - e.g. export control
    - use hardware counters (PMC)
    - FLOPS/load/store scale w/ model size due to matrix math
    - recover periodicity in kernel stats: per token (large),
        per layer (small)
    - estimate kernel role & parameter size from theoretical size
- Discussion: User-study Design in DDB, Yibo Yan, NSL meeing
    - show DDB is effective: usable, helpful in certain cases, complementary
    - competition: tracing, record&replay
    - 2 case per category: crash, deadlock, logical bug
    - time-to-localize, time-to-fix, success rate
    - questionnaire participant to rate metrics + objective comments
- Near-Optimal Online Traffic Engineering, Arvin Ghavidel, NSL meeting
    - WAN TE 5min periodicity slow ⇒ need prediction
    - sequencing programming switch very slow bc long RTT & waiting
    - traditional TE fix several paths & only solve for splits
        - easier to solve
        - less memory on router
    - topology engineering: edge-based instead of path-based
    - decentralized SDN: each switch respond immediately & program itself
        - becoming feasible bc switch becoming beefy
    - want to be reactive, so maybe less need to predict
    - ADMM: controller track mean, participants (switches)
        independently solve according to mean, in a loop
        - switches iterate multiple steps per received mean
        - multiple controller (coordinator) grouped by RTT
- MetaRL, Mahdi Alizadeh, NSL meeting
    - traffic engineering: optimal solution very slow
    - performance gap: difference for heuristics
    - DL & RL solutions suck at corner case e.g. link failure
    - challenge for MetaOps
        - need to express problem as linear program—lot of code
        - solver very slow
    - new approach: use RL to learn to maximize performance gap
    - off-policy RL thru soft actor-critic (SAC)
        - can reuse past experience, unlike on-policy e.g. PPO
        - max reward + policy entropy
- I/O Optimizations for Deep Learning on
    Distributed/Resource-Constrained Environments (Optimus-CC), Yaeyong Song,
    NSL meeting
    - GPU utilization low in LLM training bc gap
    - compress inter-stage gradient communication lossy
        - compressing forward activation would diverge
        - naive lossy compression cause higher perplexity
    - save compression error & propagate next batch
    - only compress critical path (ones that finish later)
    - reduce wall clock time to convergence
    - only advantageous if NIC slow & compute fast
- Defense: Incentivizing Efficient Delegation without Payments,
    Curtis Bechtel
    - single-proposal mechanism can do as well as any multi-step method
        - WLOG, only consider single-proposal delegation
    - multi-agent delegation:
        strategic delegation gap = adversarial delegation gap
        - delegation gap tend to 1 log inversely w/ more agent
            (assume symmetric contribution)
    - combinatorial constraint:
        downward-closed solution constraint & probing constraint
        - utility of solution is sum of component
        - constant $\alpha\beta$ delegation gap from adaptivity gap
    - Weitzman's Pandora's box: combinatorial + probe cost per element
        - principle reimburse $1-\alpha$ of probing cost
            - agent probe too much but $\alpha$ amortize for that
        - shared-cost approximation:
            different reimbursement ratio per element
            - reduce to online contention resolution scheme (OCRS)
            - agent run either $\alpha$ Pandora's box or
                $\alpha$ prophet inequality depending on whether
                probing too expensive
            - delegation gap could be ≥1 if aligned enough
- Async MoE, Coulson Liang, on behalf of Shaoyu Wang, NSL meeing
    - MoE usually wait for all AllToAll before next layer
    - async is sequential
        1. send metadata thru CPU
        1. allocate on GPU w/ NCCL
        1. NCCL CPU rendezvous: receiver tell sender target address
    - proposal: NVSHMEM (shared memory)
        - symmetric: receiving buffer (called PE) for each other GPU on
            each GPU
        - send into communication buffer w/o CPU
    - challenge:
        - CPU needs to know transfer size to
            efficiently copy out arriving buffer
            - ⇒ asyncly copy out in batches
        - if multiple send from same sender to same receiver, need to
            tell sender when available
            - ⇒ set bit w/ RDMA & busy wait
    - Steven idea: use NVSHMEM to mask old implementation latency
- Lunch in Theory: Near-Optimal Sparsifiers for Stochastic Knapsack and
    Assignment Problems, Xinyu Liu
    - stoachastic knapsack: item may be unavailable (0 value)
        - active probability ($p$,equal in this study)
        - don't know which active; need to query to know
        - only allowed to select queried active set
    - sparsification: balance accuracy & query cost
        - sparsification degree: #query / k
        - want to hedge against active probability w/ few query
    - insight: can substitute w/ value slightly lower if weight smaller
    - bucket by $1+\varepsilon$ multiple of value, query from
        lowest weight in each "large" bucket till weight exceed threshold
        - set only "small" bucket to $\varepsilon p\max v$
        - query "small" bucket naively
    - for GAP: need redundant assignment & substitution when need to "steal"
        from another knapsack
- HTML5, Web Technology class, Marco Papa
    - W3C failed to replace HTML4 w/ XML
    - changes to web standard: <https://spec.whatwg.org/>
    - goal: separate "presentation" into CSS
    - successful bc has audio/video built in: no more Flash!
    - WebM infringed MPEG-4 patent so Google had to pay Apple
    - WebSQL dropped at version 5 bc nobody implemented it
- LiVo:
    Toward Bandwidth-adaptive Fully-Immersive Volumetric Video Conferencing,
    Rajrup Ghosh, NSL meeting
    - volumetric video streaming need high bandwidth, no bandwidth adaptation
    - use 2D video codex (H.265) for 3D
        - WebRTC for streaming
    - tile depth w/ color bc GPU only support 8 parallel encoders
    - use luminance channel for depth to avoid geometry info loss
    - dynamic bandwidth splitting between color vs depth to balance RMSE
        - RMSE: root mean square error
    - frustum culling: rid invisible pixel
- Lunch in Theory: How to Measure Differences in Rankings,
    Yeganeh Alimohammadi
    - goal: individual ranking → global consensus
        - explain observed variability
    - ranking models
        - Borda count: sum of score based on rank
        - Plackett-Luce: probabilistic
    - Mallow: central ranking $\sigma$, distance $d$, dispersion $\beta$
        - $d$ usually $L_\alpha$ norm where $\alpha=1,2$
        - MCMC work in theory but not converge in practice
    - MLE estimator strongly consistent
        1. set $\alpha=1$, optimize $\sigma$ and fix it first
        1. optimize $\alpha,\beta$
        - converge bc mean is stable w/ enough samples
    - narrow sampling by only considering $\Delta$ diagonal band
        - dynamic programming to compute matching of
            spare matrix bipartite graph
    - show how predictable games are, e.g. basketball \> football
- Granula Resource Demand Heterogeneity, Coulson Liang
    - CPU pipeline complexity makes "bandwidth usage" imprecise
    - resource usage fluctuates within 10us-level interval
    - fine-grained scheduling possible now bc Quicksand & Granny
    - profile w/ hardware performance counter (PMC)
    - need "timeline": call context of function
    - Hiresperf w/ LDB & PMC polling & interrupt:
        7\% overhead at 10us interval
        - read value from dedicated core
        - future: self-report w/o interrupt
- Junzhou He, NSL meeting
    - avoid WASM timing side-channel attack
    - detect leakage from program dependence graph (PDG)
    - repair by branch removal
- A Permissions Odyssey: A Systematic Study of Browser Permissions on
    Modern Websites, Alberto Fernandez-de-Retana
    - website ask for permission in HTTP header `Permissions-Policy`
        - many syntax error
    - many permission delegate to iframe, many using wild card
    - browser only display permission prompt on parent webpage,
        not iframe address
- Not All Visitors are Bilingual: A Measurement Study of
    the Multilingual Web from an Accessibility Perspective,
    Masudul Hasan Masud Bhuiyan
    - many blind speak non-Latin-script language
    - text-to-speech bad for many non-Latin
    - alt text missing or in English
    - Google Lighthouse test let empty alt text pass
- From WebGL to WebGPU: A Reality Check of Browser-Based GPU Acceleration,
    Sthitadhi Sengupta
    - implement computation in WebGL, WebGPU, CPU on Chrome
        - compile C++ to WASM/JS
    - GPU slower for smaller size, faster for larger size
        - WebGPU vs WebGL similar except for loop-driven function
    - similar for GPU from WASM/JS
- Scrapers selectively respect robots.txt directives: evidence from
    a large-scale empirical study
    - AI/search crawler \~30% endpoint access compliance
    - AI data crawler more compliant
- On YouTube Search API Use in Research, Alexandros Efstratiou
    - people split time period for search to
        circumvent 500-video result limit
    - likely returned: more view, short, fewer channel vid, older channel
    - result delta small ⇒ time period split work poorly
- A first look into long-lived BGP zombies, Iliana Maria Xygkou
    - zombie: failure to withdraw route in downstream AS
    - BGP beacon method
    - long-lived zombie: ≥ 8.5 month
    - router can propagate zombie route (resurrect)
    - service: stuck routes observatory
- A Framework to Evaluate MPIC Security using Real-World BGP Announcements,
    Cyrill Krähenbühl
    - multi-perspective issuance corroboration (MPIC) to avoid BGP attack on
        SSL
    - deploy on cloud ⇒ lose resilience
- ru-RPKI-ready: the Road Left to Full ROA Adoption, Deepak Gouda
    - ROAs cover more than half prefix
        - not in AFRNIC & LACNIC
    - ROA issuance planning complicated by subprefix & leasing
    - most remaining prefix straightforward to ROA
- Replication: A Two Decade Review of Policy Atoms - Tracing the Evolution of
    AS Path Sharing Prefixes, Weili Wu
    - important bc prefix in same atom stick together in BGP update
        - still true; true for IPv6
    - policy atom split farther away from origin
    - TODO: this and web atom
- The Decentralization Dilemma: Performance Trade-Offs in IPFS and
    Breakpoints, Ruizhe Shi
    - chunk & hash file for content ID (CID) into Merkle tree
    - bitswap: ask for file, then download it
        - make IPFS 8x slower than HTTP
    - straggler bring down performance dramatically
    - modify bitswap to improve performance for large file
- The Developer, the RFC, and the Middlebox: An HTTP/2 Compliance Story,
    Mahmoud Attia, Ilies Benhabbour
    - server/proxy may ignore non-compliant part in request
        - should reply 400
    - asymmetric compliance between client & server
- Protocol Compliance in Popular RTC Applications, Peiqing Chen
    - different messaging app modify RTC protocol for own purpose
    - ⇒ cannot interop
- How I learned to stop worrying and love IPv6:
    Measuring the Internet Readiness for DNS over IPv6, Anja Feldmann
    - DNS marked IPv6 optional in 2004 bc cannot fragment
        - need MTS, rely on more fallible ICMP ⇒ pain
        - worse for longer DNSSEC
    - ISP still dropped IPv6 fragment bc legacy security
    - DNS over IPv6 is mostly working
- Do Spammers Dream of Electric Sheep?
    Characterizing the Prevalence of LLM-Generated Malicious Emails, Wei Hao
    - spike from GPT-4o release; \~50% spam email
    - similar content from some spammer
        - bypass word frequency template
- Somesite I Used To Crawl: Awareness, Agency and Efficacy in
    Protecting Content Creators From AI Crawlers, Elisa Luo
    - most AI crawler respect robots.txt
    - AI blocking services block crawler user-agent
- An In-Depth Investigation of Data Collection in LLM App Ecosystems,
    Yuhao Wu
    - crawl "GPTs"
    - analyze what they collect w/ LLM: include password
    - embed advertising service: can see shared context window
    - little privacy policy statement, but collect much in practice
- Tracking Internet Disruptions in Ukraine: Insights from Three Years of
    Active Full Block Scans, Florian Holzbauer
    - periodic ICMP to all Ukraine /24 block every 2hr
    - more fine-grained method than IODA
    - ISP move address out from frontline, some to Amazon
    - winter outage more in edge & frontline
    - power outage overlap&correlate w/ network outage
    - Russian army damage caused specific outage in Kherson
- Learning AS-to-Organization Mappings with Borges, Fabián E. Bustamante
    - AS2Org rely on WHOIS/PeeringDB `org_id`
    - use LLM to extract info from RIR text field
- Sibling Prefixes: Identifying Similarities in IPv4 and IPv6 Prefixes,
    Oliver Gasser
    - dual-stack domain in OpenIntel DNS data
    - find matching pair w/ highest Jaccard similarity
        - tuning algorithm
    - 76k sibling, over half have some organization name
- Have you SYN what I see?
    Analyzing TCP SYN Payloads in the Wild, Dario Ferrero
    - reactive telescope: respond to packet
    - 3/4 are HTTP GET
- Patchwork: A Traffic Capture and Analysis Platform for
    Network Experiments on a Federated Testbed, Nishanth Shyamkumar
    - FABRIC network: testbed open for routing research
- Congestion Patterns in a Large-scale RDMA Datacenter, Soudeh Ghorbani
    - congestion of AI training center moved from edge to core
        - due to priority-based flow control (PFC) preventing last-hop drop
    - unbalanced core from burst; revealed by PFC
    - telemetry type (PFC) more important than frequency
- The SAP Cloud Infrastructure Dataset: A Reality Check of Scheduling and
    Placement of VMs in Cloud Computing, Arno Uhlig
    - public dataset of CPU, mem, network, storage of VM & long-running tasks
    - resource allocation highly imbalanced
    - CPU usually overprovised; memory closer to capacity
- FP-Inconsistent: Measurement and Analysis of Fingerprint Inconsistencies in
    Evasive Bot Traffic, Hari Venugopalan
    - bot detection vs evasion
    - pay bot traffic service to visit distinct obfuscated URL
    - half not detected
    - often evade if can support browser plugin/ from "iPhone"
        - ⇒ forge browser attribute
    - often inconsistent
        - temporal e.g. changing attribute from same device
        - spacial e.g. nonexistent iPhone screen size
    - TODO: learn from these bots
- CookieGuard: Characterizing and Isolating the First-Party Cookie Jar,
    Zubair Shafiq
    - make cookie "1st-party" w/ `document.cookie`, then 3rd-party read&write
        - not blocked bc 1st-party
        - commonly in main frame
    - exfiltration, overwrite, delete
    - delete sometimes bc accidental name collision
    - browser extensions: intercept & partition Cookie jar
        - break SSO but not many sites
    - for dev: running 3rd-party in main frame gives it full control
- Canvassing the Fingerprinters:
    Characterizing Canvas Fingerprinting Use Across the Web, Elisa Luo
    - no need JS/consent
    - fingerprint fingerprinting script the same way they fingerprint
    - extract rendered canvas as base64 image ⇒ know emoji&font
        - learn OS, browser, GPU, default font size, etc.
    - some for CDN security
    - adblocker list 45% of canvas fingerprinting, but
        only block 5% bc 1st-party exemption
- Where in the World Are My Trackers?
    Mapping Web Tracking Flow Across Diverse Geographic Regions, Robert Ricci
    - important to know if tracker from another country bc jurisdiction
    - visit regional popular websites w/ browser + DNS + traceroute
        - geolocate w/ recent technique
    - Europe largest hub for intercontinental tracker
- Fingerprinting QUIC clients, Seungju Lee
    - Safari inconsistent QUIC support, other browsers good
    - different connection ID (CID) across implementations
- Chunk-fu: Fingerprinting QUIC implementations using fragmented frames,
    Karthik Nishanth Sengottuvelavan
    - QUIC TLS handshake frame could be chunked, method unspecified
    - fingerprint how chunking done, runtime (big O)
- Passively Inferring Network Availability and Configuration from
    NTP Pool Clients, Paul Chung
    - network time protocol for passive measurement
        - use NTP pool bc anyone can reserve
    - ground truth: US hospital ransomware report
    - fingerprinting by hashing less-volatile NTP header
- ASINT: Learning AS-to-Organization Mapping from Internet Metadata,
    Yongzhe Xu
    - prune news w/ LLM → named entity recognition (NER) → RAG
        - TODO: how prune?
    - cluster AS of the same organization
- When Blocks Go Missing: The Timeliness and Trustworthiness of
    Blockchain RPC Providers, Ye Shu
    - most user use remote block chain node thru RPC
    - inconsistent states give opportunities for massive censorship & attack
    - Binance smart chain (BSC) network:
        many have multi-second delay/ missing block
- How Do You Know My Name?
    Investigating The Role of Domain Names for
    Target Reconnaissance among Web and IPv6 Scanners, Sebastian Kappes
    - network telescope (dark net) unused IP address waiting for scanner
        - but IPv6 scanning focused so may have no traffic
        - use honey domain name to attract scanner
    - most scanner scan immediately after getting DNS response, but
        few wait weeks
        - early scanner tend to TCP/UDP; late scanner ICMP
- Towards a systematic benchmark framework for
    evaluating darknet-analysis methodologies, Max Gao
    - use signature from historic outage
    - DarkVec not much better than random; DarkSIM works somewhat
- The Potential of Erroneous Outbound Traffic Analysis to
    Unveil Silent Internal Anomalies, Andrea Sordello
    - outbound traffic may be erroneous
        - lack of response to ICMP error signal mistake
    - capture from campus network w/ SDN monitor
    - reveal malicious software & configuration mistake
- Identifying Disruptive Patterns in Internet Background Radiation, Xie Qiu
    - <https://ioda.live> outage viz
    - background radiation (telescope) to see traffic from /24
    - problem: spoofing, burst
    - hard to fingerprint scanner bc distributed
    - low and slow "scanner" from china AS, w/ many source IP
        - possibly from CGNAT
- IMC 2025 Student Workshop Keynote, Arpit Gupta
    - digital inequity, vs secure & performant
    - 100+billion spent, based on fake data from ISP oligopoly
    - broadband querying tool (BQT): what user see from different IP
    - ISP not executing after getting fund (CAF program)
    - speed test data lack context of subscription tier
    - collaborate w/ state government
    - most ML for network don't generalize
    - mindset: make impact, ~~publish paper~~
- SplatPose: On-Device Outdoor AR Pose Estimation Using Gaussian Splatting,
    Rajrup Ghosh, NSL meeting
    - perspective-n-point (PnP)
    - image retrieval (slow) vs rendering-based (fast)
    - appearance modeling to deal w/ different lighting
    - hierarchical depth sorting for fast 3D Gaussian rendering
- Towards Microsecond-Scale vm Core Provisioning Agility on
    Serverless Platforms, Yibo Yan, NSL meeting
    - data-driven workload demanding, unpredictable, bursty, but has deadline
    - ⇒ over-provisioning (waste), autoscaling (too slow)
    - horizontal scaling slow (10s, 10s of ms)
    - ⇒ proposal: prioritize vertical scaling (add core to VM)
        - microsecond core reallocation (redistribute)
    - FlusOS: library OS, work-steal, scale up/down w/ host
- Hybrid Data-Driven and Simulation-Driven Prediction of
    mmWave Network Performance, Zihao Feng, NSL meeting
    - mmWave high data rate \~40Gbps
    - high center frequency ⇒ wider spectrum unoccupied (B)
        ⇒ higher bandwidth
    - phased array cause side lobe ⇒ interference
    - data-driven simulator: protocol-based simulator w/ RL
    - per-beam received signal strength (RSS, physical layer)
        → RL → simulator
    - KL divergence loss between simulator throughput and
        measured ground truth
- [Steve Jobs President & CEO, NeXT Computer Corp and
    Apple. MIT Sloan Distinguished Speaker
    Series](https://www.youtube.com/watch?v=Gk-9Fd2mEnI), 1992
    - attack operational productivity w/ software, not management
    - "object"
        reusability made NeXTSTEP attractive bc programmer could write 20% code
        to make the same "mission critical" application
        - translate to "package" reuse today
    - bright people produce stuff reused by others
    - all decision maker should buy into the decision
        - when hiring high-level people: expect them to tell you what to do,
            not the other way around
    - take long term view on people: tolerate short-term mistakes to
        build team
    - view manufacturing as competitive advantage
        - view manufacturing as software engineering but w/ hardware
        - start from the software to design hardware
- Defense: *Automated Reproduction of Bug Reports for Mobile Applications*,
    Zhaoxu Zhang
    - bug report have missing/wrong step
    - split & reorder actions in sentences for steps
    - Markov decision process (MDP) + Q-learning for globally optimal steps
        - ignore hidden state; only consider UI state
    - optional: search w/ Markov chain from UI transition graph (UTG)
    - intermediate representation to help validate non-crash bug reproduction
- WinCC: *A step by step guide for a successful proposal*, Tamim Ahmed
    - find application of thing you worked a lot on
    - can reuse stuff; do not reinvent the wheel
    - proper timeline & cost (talk to financial expert)
- Theory Lunch: *Towards Publicly Verifiable Cryptography: Obfuscation,
    Fully Homomorphic Encryption, and Proof Carrying State*, Miryam Huang
    - computationally impossible to obfuscate a circuit $C$ in
        plain setting s.t.
        new circuit $C'$ reveal no information about $C$'s implementation
        - even w/ quantum computing/state
        - workaround: weaker as indistinguishable obfuscation;
            oracle model to help obfuscater; restrict circuit class
    - in quantum setting, obfuscate $Q:=(C,\psi)$ w/ auxiliary state $\psi$
    - proof for fully homomorphic encryption (FHE)
        - succinct non-interactive argument (SNARG)
    - proof-carrying state (PCS): quantum proof-carrying data (PCD)
        - useful bc quantum state not cloneable
- Theory Lunch: *Proper Learnability and the Role of Unlabeled Data*,
    Julian Asilis
    - proper learning: learned fn $h$ not in hypothesis class $\mathcal H$
        - e.g., majority vote for binary classification,
            multiclass classification
        - why limited hypothesis class: learnablility
    - in PAC learning,
        having infinite unlabeled data does not change statistical difficulty
        of learning
        - but make learnability always proper
    - distributional SRM: regularize distribution of $h\in\mathcal H$
        - e.g., Bayesian learner
- Theory Lunch: *An Equivalence Between Fair Division and
    Wagering Mechanisms*, Jens Witkowski
    - divide multiple kind of goods among multiple agent vs. wagering
        - one-to-one correspondence
    - incentive compatibility: no more profit by lying about preference
    - individual rationality: participant expect non-negative utility
- *Job talk: Expectation vs Reality:
    How Network Abstractions Impact Internet Security*, Paul Pearce
    - routing is abstraction for Internet scanning
        - e.g., different route when using HTTP vs HTTPS
    - ECMP cause packet to go thru different AS → country → censorship
        - ⇒ need to build exact packet for traceroute
        - censorship/ no censorship due to routing bc source IP/port, etc.
    - IPv6 impact overlooked in security community
    - LSTM RL system to generate IPv6 address upper-64 bit
        - domain knowledge for lower-64 bit
        - IMCP6 port scan show many home router
            - accidentally public IP due to no NAT; many CVE
        - ⇒ abstraction change: default deny → default allow
- Theory Lunch: *Vote Delegation through the Lens of Metric Distortion*,
    Alan Grayson York
    - delegating vote to informed voter reduce metric distortion from
        $\theta(\alpha)$ to $\theta(\sqrt{\alpha})$
        - assume 2 candidate for linear preference spectrum
        - if
            informed voter among total is uniformly distributed among
            preference spectrum
        - not if informedness is i.i.d.
    - assume voter delegate vote to informed neighbor voter if expect them to
        vote better
    - limitation: unrealistic assumption
- Guest Talk: *Computational Homogenization for Inverse Design of
    Surface-based Inflatables*, Yingying (Samara) Ren, ISTA
    - goal: simple fabrication state, transform to
        complex&stable target state
    - surface-based inflatable: flat to 3D
    - analyze property of infinite sheet for
        periodic unit cell w/ different parameter using periodic homogenization
        w/ mesh
    - use X/Y scale factor & bending stiffness to
        reverse engineer the pattern needed
- [How to
    Enhance Your Immune System | Dr. Roger
    Seheult](https://www.youtube.com/watch?v=N5DAW8mkJ6Y), Andrew Huberman
    - long-wavelength light in sun benefit health
        - they penetrate skin
        - trigger mitochondria to produce melatonin, antioxidant
        - mitochondria produce less ATP as we age
- [The Science of Scientific
    Writing](https://www.usenix.org/sites/default/files/gopen_and_swan_science_of_scientific_writing.pdf),
    George D. Gopen, Judith A. Swan, American Scientist, 1990
    - writer responsible to make reader understand
    - use structure reader expect
        - verb immediately after subject
        - each unit of discourse should serve single point
        - put emphasized stuff at "stress position", like end of sentence
    - put context & known stuff at "topic position", like beginning
    - use strong action verb
- Thesis proposal: *Incentivizing Efficient Delegation without Payments*,
    Curtis Bechtel
    - delegation motivation: outside contractor (agent) may not optimize for
        employer's (principal) need
    - probing constraint: cost, combination limit, etc.
    - game: principal set constraint; agent probe, propose solution;
        principal accept one best proposal iff satisfy constraint or reject all
    - delegate utility vs non-delegate utility: use agent vs as if
        principal doing task themselves
        - $\alpha$-fraction delegation gap: fraction between utility
    - goal: $\alpha → 1$ w/ more agent in
        competitive delegation w/ stochastic probing
    - if probing has cost (Pandora's Box problem),
        generally no constant $\alpha$ bound
    - strategic delegation reduce to adversarial delegation (agent want to
        minimize principal utility)
- *Intelligent, Robust and Trustworthy AI: Managing GenAI Challenges,
    Next Phase of Hybrid AI Models and Enterprise AI for
    Mission-Critical Applications*, Amit Sheth
    - difficult to detect if text generated
    - RLHF reduce hallucination
    - tweak model to avoid hateful generation
    - neurosymbolic: neural AI combined w/ symbolic cognition AI
        - knowledge graph auxiliary to DL, bring explainability
        - deep infusion
    - what do you have what other do not
- *Scalable $k$-Means Clustering for Large $k$ via
    Seeded Approximate Nearest-Neighbor Search*, Jack Spalding-Jamieson
    - k-nearest neighbor w/ approximate radius
        - metric: recall; impossible to guarantee
        - ∃ sublinear heuristic
        - search graph almost universally best
        - other application: quantization, space partitioning
        - initialization does not matter if $n$ and $k$ large, running Lloyds
    - $k$-means do nearest neighbor search each iteration
    - hierarchical navigable small world (HNSW) perform well
        - start w/ approximate nearest neighbor graph of centroid
        - prune edge to sparsify; randomly sample centroid for higher layer
        - start from highest layer, do greedy local beam search to
            find best centroid on each layer
        - "seed point" to start search: choosing from
            previous assignment give big speedup
- *Full Proportional Justified Representation*, Jiasen Liu
    - representative selection: majority vs cohesion
    - approval-based multi-winner election
    - justified representation (JR):
        large cohesive group should have a winner
        - large cohesive group: portion deserve a winner, has common approval
        - but not fair; too weak
    - strong cohesiveness ($\ell$-cohesive): portion deserve $\ell$ winner,
        has common approval of $\ell$ candidate
    - weak cohesiveness (weakly $(\alpha,\ell)$-cohesive), common approval of
        $\alpha$ candidate; stronger guarantee
    - non-transferable vs transferable (collective) utility: some voter in
        group satisfied (stronger) vs all
    - 4 combination of (strong/weak cohesiveness)
        × (non-transferable/transferable utility)
    - harder (coNP) to verify than finding one solution
    - priceability: voter pay for
        candidate they approve under constant budget
        - priceability imply FPJR
            (full proportional justified representation,
            weak cohesion + transferable utility) by bounding
- *What uniform symmetric distro can a shallow circuit produce*, Kewen Wu
    - circuit: combination of logic gate mapping $m$ input bit to
        $n$ output bit
    - symmetric: output w/ same Hamming weight are equally likely
    - motivation: compute parity (or something else) of
        $n-1$ bit w/ shallow circuit → distro sample
        - parity (xor): only e.g. where computation hard but sampling easy
    - impossible to read 1 bit to decode compressed data
    - only 6 case of shallow circuit (local function) mapping from
        uniform distro to uniform distro
        - equal to at most 2-local
        - cannot output 1 only on 1/3 majority bc deviation from 1/3
        - cannot do majority bc lack of
            cutoff among either independent group (neighborhood) or
            independent bit
- Defense: *Efficiency in Privacy-Preserving Computation via
    Domain Knowledge*, Weizhao Jin (advisor: Srivatsan Ravi)
    - homomorphic encryption on selective model parameters (vis mask) to
        reduce overhead
        - filter by commonly-used formula for parameter sensitivity
        - optimize privacy budget, computed via integration
    - entity resolution: dedup point in 2 dataset
    - simulate ReLU via polynomial function bc HE only support + ×
        - balance degree (slow) and accuracy
    - network path validation: avoid sending info on all node
        - backward propagation to validate path for
            forward speed assuming few malicious
        - XOR hash w/ zero-knowledge proof each pair
- [I Slept With 100 Men in
    One Day | Documentary](https://www.youtube.com/watch?v=mFySAh0g-MI)
    - many man would do anything to have sex
    - OnlyFans is a huge money printer but also a slippery slope
- [The Creator Of Elixir - Top Shelf
    7](https://www.youtube.com/watch?v=-mFJ5rPbY_w)
    - Go has huge foot gun in exchange for ability to write lower level code
    - most problem are solved; should just use library
    - Jose Valim see Rust as functional bc explicit mutability
    - Jose think loop hard in immutable language
    - Jose was bitten by PL paper w/ slow implementation, and
        still does not understand the math in his paper as a coauthor
    - library that
        cannot evolve w/o breaking backward compatibility is either a lie or
        poorly designed
- [Credit card interest and
    interchange fees](https://www.youtube.com/watch?v=OceYCEexDqQ)
    - credit card companies make most money from charging merchant percentage
    - ordinary people pay for the benefit high-end card user get
- [Saagar Enjeti: Trump, MAGA, DOGE, Obama, FDR, JFK,
    History & Politics | Lex Fridman Podcast
    \#454](https://www.youtube.com/watch?v=9xz8i90Hp2A)
    - America spirit highly influenced by
        Scottish-Irish about not trusting authority, fighting, freedom
    - performance as politician is not very correlated with personal life
    - Washington DC is itself a creature not caring about even the president
    - personnel selection is key bc many decision are made by them
    - lower down can brick president order by delaying
    - US immigration is crowded by relative of citizen
    - managerial revolution (virus): not known what is going on lower down
    - true power show when ruling w/o having the position
    - mainstream media ask dummy question at white house
    - stealing election was common and unhinged in US in the last century
- [Dario Amodei: Anthropic CEO on Claude, AGI & the Future of
    AI & Humanity | Lex Fridman Podcast
    \#452](https://www.youtube.com/watch?v=ugvHCXCOmm4)
    - scaling law: model do better w/ bigger network & training time & data;
        not seem to stop
    - model learn local pattern, larger scale pattern, then
        long range correlation, etc. as they grow
    - model feeling dumber likely bc different system prompt, user prompt,
        luck, or perception
    - hard to make model both helpful/polite and concise/safe
    - targeted regulation is needed to
        not have people radically against regulation
    - mechanistic interpretability is a green field in AI
    - constitutional AI for RL: AI to rate AI response based on
        prompt about principle
    - important thing is what ultra good AI can do
    - Amanda Askell is likely the human who talked most to Claude
    - goal is for Claude to be helpful in front of million of people
    - model try to please as many people by default, instead to
        get best result, encourage it to not care
    - clear prompting: explain concept to model when
        talking about what you want, w/ example
    - anthropomorphize w/ model: can ask why model refuse to answer
    - use strong word to make model do something, e.g., never ever vs do not
    - not failing signal failure bc not trying hard enough, but need to
        understand high-risk failure
    - interesting idea: model refuse to talk if boring and just quit
    - best way to measure model ability is bleeding edge research you do
- Defense: *Real-time Multi-Resolution Neural Networks for Hand Simulation*,
    Mianlun Zheng (Advisor: Jernej Barbič)
    - from joint angle, simulate bone, tendon, muscle, vein, nerve, fascia, …
    - application: medical education, robotics, Metaverse,
        physical therapy (committee)
    - average (interpolate) 6 MRI scan of hand pose by
        calculating plastic strain & min energy function for equilibrium
    - pattern matching bad: need huge data; no anatomy (dumb)
    - tendon simulation: rod model; attach bone; emulate force from forearm;
        hook → tunnel to slide through
    - fascia: triangle mesh + cloth solver; fat: FEM simulation; nail:
        rigid point cloud in skin
    - high accuracy: < 1mm error against MRI
    - real-time neural net challenge: nets in graphics slow;
        real-world usage need < 1ms; existing libraries overlook small model
    - need: change level of detail (LOD) for Metaverse
    - animation: deform character to vertices
    - joint angle → linear blend skinning → net to
        reduce residue → real-time output
    - LOD support: more vertex each level; restriction vs prolongation to
        downsample & upsample
        - go up & down by level
        - each level each region (by unity construction)
            separate net → small net → efficient
    - further performance: reduce joint by perturbation simulation;
        PCA reduction for each region
    - hot cache performance: lower output dimension & faster than prior work;
        much faster on high level
- [Measuring context switching and memory overheads for Linux
    threads](https://eli.thegreenplace.net/2018/measuring-context-switching-and-memory-overheads-for-linux-threads/)
    - Native POSIX Thread Library (NPTL) & futex several times faster than
        old Linux thread
    - bearable latency: on his i7-4771 in 2018,
        multicore context switching took \~1.5µs, same core switching \~2.5µs,
        launching thread \~5µs, launching process \~22.5µs\
        comparison: memcpy 64 KiB took 3µs, Goroutine switching took 170ns
    - lazy memory: 8 MiB virtual via `ulimit` (VM), \~8 KiB resident (RSS)
        without touching stack
- [Optimal Protocols for Studying & Learning,
    Andrew Huberman](https://www.youtube.com/watch?v=ddq8JIMhz7c)
    - neuroplasticity apply during fast eye movement sleep
    - focus & alertness is how remember; sleep is prerequisite; meditation,
        NSDR are tool
    - testing help remember; test ASAP after exposure
        - best be open-ended, short answer, minimal prompt,
            require critical thinking
        - do not matter for memory if wrong
    - perceived familiarity hinder memory
    - gap effect: pause in talk greatly reinforce memory
- [ChatGPT from Scratch: How to
    Train an Enterprise AI Assistant • Phil Winder • GOTO
    2023](https://www.youtube.com/watch?v=N53Gsz0Gm4c)
    - post-GPT are decoder-only
    - logistic regression is often superb for domain-specific task
    - RLHF degrade performance
    - parameter-efficient fine-tuning (PEFT):
        use adapter alongside frozen model
    - quantization massively reduce RAM usage
    - Falcon-7B LLM: used in demo, said to have cleaned training data,
        open-source
    - fine tuning demo done on V100 in Colab
- [How Smartphones Shrink Our
    Brains](https://www.youtube.com/watch?v=GLD6chdFjA0)
    - anticipation trump focus
    - habit to rely on tool kill memory
    - trying to split attention make though shallow
    - paper is better for thinking (I think large screen help)
