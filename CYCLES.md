## Step 0: Perplexity. 

Step 0: Perplexity. I have no clue what I’m doing. Its going to take me a while before I understand this problem fully. I might have to read every single file. I’m not good with Rust, just to make that clear.


Step 1: Understand the problem. Okay, so after reading the README.md and CLIENT.md files, I believe my job is supposed build a scheduling system that decides which job should be assigned to which available worker and when, but the system has limited resources. I can’t have more than 8 jobs running simultaneously, spend more than 100 budget points at any time, or assign a job that requires more budget than is currently available. Ideally, the jobs must be finished as fast as possible and there’s… 1000 jobs. So, according to the CLIENT.md file, there is two types of jobs, Io and Cpu, with every job having a randomly generated duration. The client says that both types of jobs execute the same CPU-bound loop. So, the Io and Cpu labels determine their modeled budget costs, not their actual execution behavior. There is then the two resources and their limits. First off, we have workers, 8 of them specifically, meaning I can have 8 jobs going but not yet completed. As mentioned earlier, I also have 100 budget points. I’m gonna make a little example here to help me visualize: Job A (Io) : 10, Job B (Cpu): 35, Job C (Io): 10, Job D (Cpu) : 35. This is 90 budget points used, so I’m left with 10 so I can start another Io job but not a Cpu one. Even if I have the workers available to start the jobs, I’m out of budget so balancing is important. I think I'm going to ask AI for an initial test or something and see what happens.

## Initial Performance Measurement

Command:
cargo test --release compare_solution_with_baseline -- --ignored --nocapture

Results:
- Number of jobs: 1000
- Baseline makespan: 199.165 seconds
- Solution makespan: 199.106 seconds
- Baseline: runs/1796440642639-17652
- Solution: runs/1796440841757-17652
- Time saved: 0.059 seconds
- Improvement: 0.03%
- Test result: Passed


