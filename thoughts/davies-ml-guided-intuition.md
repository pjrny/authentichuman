---
title: The model is not the mathematician. The model is the hint.
slug: davies-ml-guided-intuition
date: 2026-12-20
tags: science; AI; math; interactive tool; How AI Invents New Math
summary: Davies et al. (Nature 2021) used ML saliency as a hint for human intuition — a new knot quantity, natural slope, and a hypercube decomposition for Kazhdan-Lusztig polynomials. The first conjecture was killed by braids; the model never proves.
---

The model is not the mathematician. The model is the hint.

Davies et al., Nature 2021 - Advancing mathematics by guiding human intuition with AI - did not ask AI to prove a theorem. It asked AI to do what humans are bad at at scale: spot that a relationship might exist, and point to which inputs matter.

The loop is the whole method:

1. Hypothesize -> 2. Generate Data -> 3. Train Model -> 4. Attribute -> 5. Conjecture -> 6. Prove

A mathematician suspects X(z) might predict Y(z). You generate pairs (X, Y) from a distribution P_Z. You train a supervised model f-hat to predict Y from X. If f-hat beats chance on held-out data, there may be something there. Then you interrogate f-hat with gradient saliency - d(y-hat)/d(x_i) - to see which inputs it is sensitive to. That tells you where to look. You then propose a human-interpretable closed form f-prime, and you prove it yourself. The model never proves.

Two case studies, two fields, one loop. Both trained in hours on a single GPU.
## Case 1 - Knots: signature from cusp geometry
Hypothesis: hyperbolic invariants predict algebraic invariants.

X = geometric invariants of a hyperbolic knot K. Y = signature sigma(K), an integer encoding surfaces bounded by the knot.

The model predicted sigma from geometry far better than chance. Saliency said: ignore most geometry. Focus on three cusp invariants - the real and imaginary parts of the meridional translation mu and the longitudinal translation lambda.

That led to a new quantity humans had overlooked:

natural slope(K) = Re(lambda / mu)

Geometrically: realize the meridian as a geodesic gamma on the Euclidean cusp torus. Fire a perpendicular geodesic gamma-perp. It returns and hits gamma after travelling along a longitude minus some multiple of the meridian. That multiple is the slope. It need not be an integer.

First conjecture:

|2 sigma(K) - slope(K)| < c1 * vol(K) + c2

Supported on large datasets. Then killed by braids - specifically constructed 4-, 5-, and 6-braid closures designed to be counterexamples.

The corrected, proved theorem (Davies, Juhasz, Lackenby, Tomasev, Geometry & Topology 2024):

|2 sigma(K) - slope(K)| <= c * vol(K) * inj(K)^-3

Where vol is hyperbolic volume, inj is injectivity radius. Across datasets, c >= 0.23392, and it would be reasonable to conjecture c <= 0.3.

Why it matters: one of the first results connecting algebraic and geometric invariants of knots. It implies signature controls non-hyperbolic Dehn surgeries, and natural slope controls genus of surfaces in R_+^4 bounded by the knot. A simple, profound connection in an extensively studied area that had been missed.

Datasets: all knots up to 16 crossings (~1.7M, Regina census), random 80-crossing diagrams (~1M, SnapPy), plus braid closures built to break the first conjecture (4-braids n=11,756, 5-braids n=13,217, 6-braids n=10,897).
## Case 2 - Representation theory: KL polynomial from Bruhat interval
The combinatorial invariance conjecture (40 years old, still open in full): the Kazhdan-Lusztig polynomial P_{e,w}(t) for a pair in symmetric group S_N should be computable from their unlabelled Bruhat interval - just the directed graph, no labels.

Hypothesis: the interval predicts the KL polynomial.

The model predicted KL coefficients from the Bruhat interval with reasonably high accuracy. Playing with input encoding mattered: a subgraph inspired by prior work was particularly predictive.

Attribution then did the real work: salient subgraphs over-represented extremal reflections - those of form (0,i) or (i,N-1) for S_N - at the expense of simple reflections (i,i+1). Edge labels were NOT given to the network and are NOT recoverable from the unlabelled interval. Yet the model had learned to care about extremal vs simple.

That led to a decomposition: every Bruhat interval splits into a hypercube induced by extremal edges + a graph isomorphic to an interval in S_{N-1}.

Theorem (Blundell, Buesing, Davies, Velickovic, Williamson): Every Bruhat interval admits a canonical hypercube decomposition along its extremal reflections, from which the KL polynomial is directly computable via a formula in the supplementary material.

Conjecture (still open in full): the KL polynomial can be calculated with ANY hypercube decomposition using that formula. If proven, it would settle combinatorial invariance for symmetric groups.

Verified computationally for all ~3M intervals in symmetric groups up to S7, and >130k non-isomorphic intervals sampled from S8 and S9.
## Try it yourself
I rebuilt the core loop as a free tool you can run in your browser:

Tool: [Davies Intuition Lab - Test Bed for Intuition](../davies-ml-guided-intuition-mini/)

Three labs:

Knot Lab: generate synthetic knots, train, see attribution point to mu/lambda, test Conjecture 1 vs Conjecture 2 - Conjecture 1 fails on braids, Conjecture 2 holds.
Bruhat / KL Lab: pick a Bruhat interval, see extremal reflections overrepresented in saliency, toggle hypercube decomposition.
Euler Rediscovery: V, E, volume, area -> F. Attribution says V and E matter, volume/area do not. Test V - E + 2 = F.

Teaching simulation with synthetic data, not real SnapPy / real KL computation.
## Counter-evidence - what Davies et al. does NOT prove
The first knot conjecture was wrong. The clean |2 sigma - slope| < c1*vol + c2 form was supported on large datasets and then disproved by deliberately constructed braids. ML-guided intuition can point you at a false conjecture with high confidence. The braid dataset was built to kill it - that is the method working, but only because humans did adversarial sampling.
Saliency is not causation, not proof. Gradient saliency methods are known to be unreliable when they are sensitive to factors that do not contribute to prediction (Kindermans et al., The (Un)reliability of Saliency Methods). They can produce plausible-looking maps even when the model is not using those features causally. Davies et al. used saliency as a hint, then did human math. If you skip the human step, you get a heatmap, not a theorem.
Results hold only for P_Z, the distribution you sampled. The paper is explicit: results hold only for the distribution P_Z, not the whole space Z. Change the distribution - e.g. braid closures vs random knots - and the conjecture can break. That is why the braid counterexample matters.
No proof by model. The model did not prove the knot theorem. Humans proved it. The model did not prove the hypercube decomposition theorem. Humans proved it. The KL conjecture that would settle combinatorial invariance is still a conjecture.
Combinatorial invariance still open. Follow-ups have proved it for elementary intervals, lower intervals, and standard hypercube decompositions, and Feb 2026 work continues on large hypercubes. As of Dec 2026, the general statement - any hypercube decomposition works for any interval - is still not proven. Do not claim Davies et al. solved it.
Requires large, computable datasets. The framework needs ability to generate large datasets of representations and patterns detectable in calculable examples. If you cannot generate X,Y pairs cheaply, or if the function is too hard for the model to learn, the loop stalls. The converse is not true: failure to predict does not mean no relationship exists.
Human bottleneck remains. The mathematician must propose the hypothesis, choose X and Y, choose P_Z, interpret saliency, propose f-prime, and prove it. The paper's contribution is a test bed for intuition, not an autonomous mathematician.
Small-model, single-GPU, but expert-heavy. Models trained in hours on one GPU - cheap compute, expensive expertise. The value is not scale, it is the workflow: predict -> attribute -> conjecture -> prove.

Verdict: Best demonstrated yield in this series for human-machine discovery where proof is still human. Use it to decide what is worth pursuing and where to look, not as a replacement for proof.
## Sources
Davies, A., Velickovic, P., Buesing, L. et al. Advancing mathematics by guiding human intuition with AI. Nature 600, 70-74 (2021). https://doi.org/10.1038/s41586-021-04086-x
Davies, Juhasz, Lackenby, Tomasev. The signature and cusp geometry of hyperbolic knots. Geometry & Topology 28 (2024) 2313. arXiv:2111.15323
Blundell, Buesing, Davies, Velickovic, Williamson. Towards combinatorial invariance for Kazhdan-Lusztig polynomials. And follow-ups on hypercube decompositions for elementary / lower intervals.
Kindermans et al. The (Un)reliability of Saliency Methods.

## Series status

Day 13 of How AI Invents New Math.
