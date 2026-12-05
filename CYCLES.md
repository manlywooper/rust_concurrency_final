## Step 0: Perplexity. 

Step 0: Perplexity. I have no clue what I’m doing. Its going to take me a while before I understand this problem fully. I might have to read every single file. I’m not good with Rust, just to make that clear.

## Step 1: Understanding the Problem

Step 1: Understand the problem. Okay, so after reading the README.md and CLIENT.md files, I believe my job is supposed build a scheduling system that decides which job should be assigned to which available worker and when, but the system has limited resources. I can’t have more than 8 jobs running simultaneously, spend more than 100 budget points at any time, or assign a job that requires more budget than is currently available. Ideally, the jobs must be finished as fast as possible and there’s… 1000 jobs. So, according to the CLIENT.md file, there is two types of jobs, Io and Cpu, with every job having a randomly generated duration. The client says that both types of jobs execute the same CPU-bound loop. So, the Io and Cpu labels determine their modeled budget costs, not their actual execution behavior. There is then the two resources and their limits. First off, we have workers, 8 of them specifically, meaning I can have 8 jobs going but not yet completed. As mentioned earlier, I also have 100 budget points. I’m gonna make a little example here to help me visualize: Job A (Io) : 10, Job B (Cpu): 35, Job C (Io): 10, Job D (Cpu) : 35. This is 90 budget points used, so I’m left with 10 so I can start another Io job but not a Cpu one. Even if I have the workers available to start the jobs, I’m out of budget so balancing is important. Pretty sure that's the gist of the problem but I still have no clue how I'm gonna implement it, but we'll get to it. I think I'm going to ask AI for an initial test or something and see what happens.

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

So, I ran a test and based on these results it looks like the current starting implementation is working, so that's good. It did take a while for the jobs to complete though so I can see why we need to make it faster. This is a good reference point for when I actually start tweaking the code.


## Step 2: Engage with the Problem

Step 2: I have the smallest clue of how to start working on the code, and I don't know if it will work but I'll write it anyway. Since resource management seems to be the biggest factor I've been seeing, the CPU budget especially. So, originally the system reserved the CPU budget when a worker starts executing a job, however the assignment says that dispatched jobs reserve resources until completion, so I think I'm going to move the budget reservation into the on_dispatch() function. The next problem lies with the worker threads which is going to involve mutex. I will need to consult here since I do not have a good understanding of Mutex, rc, Arc and so on. Okay, so after the consultation I understand now that the receiver mutex is basically being held while a worker executes its job, which in turn prevents other workers from receiving jobs, so this obviously has to be changed. So, we edit run_worker() so that the mutex is released as soon as it receives a job. That's all I have for now, I'll have separate paragraphs for separate problems that I encounter.

So the next issue I see is the shutdown condition, which pretty much lets the original implementation stop during a temporary gap between job arrivals. That needs to be changed but I don't really have a clue as to how, but preferably I think you would want it to stop when the manager only stops when the producer has closed arrivals and the waiting queue is complete. I consulted and I at least had a good idea this time around. Ran into a minor error with the curly brackets but they've been fixed. 

I ran cargo test --all-targets and got these results: 17 passed, 0 failed, 1 ignored.


