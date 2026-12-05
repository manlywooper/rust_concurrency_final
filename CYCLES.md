## Step 0: Perplexity. 

Step 0: Perplexity. I have no clue what I’m doing. Its going to take me a while before I understand this problem fully. I might have to read every single file. I’m not good with Rust either, just to make that clear. I recognize some terms I'm familiar with from our previous classes like workers and threads, and I've seen Mutex and Arc though I'm not very confident with my understanding of them. Every thing else seems mostly unfamiliar, so we'll see how well I understand this problem.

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

I have no clue what the other problems can be so I'm going to consult. So the next problem is in the pop() function, as it only checks the first job which I can see now with the pop_front(). So I assume if we had a queue like this: Job A: 35 budget points, Job B: 10 budget points, Job C: 10 budget points. Basically, if I had 30 budget points left then Job A won't be able to run, but Jobs B and C could but they're being blocked by Job A, so that's an obvious issue. Currently, the code returns None and just leaves the jobs waiting so I'm going to attempt an idea of how this could be solved. All I can offer is ideas since I'm not good with Rust. I do believe there has to be some sort of iteration so that we can go through the queue and find the first job that fits with the capacity that we have. We can return None if nothing is found. Then we can remove the index where that job is at and return it. Its a pretty simple solution but I do think it works but I'll consult just in case. I implemented my idea, so now I'm gonna run another test to make sure the pop() functiond doesn't break anything. It didn't. I assume I need a test now to truly see what it does so I'm gonna go consult and see what type of test to use. So I added a test to tests.rs, and this should basically do what I was discussing earlier in this paragraph, where the job that fits the capacity will get chosen while the other jobs that have a larger requirement stay in the queue. I'll test it now. Test result was: 18 passed, 0 failed, 1 ignored.

After changing the code a little bit I should probably now run this command again: cargo test --release compare_solution_with_baseline -- --ignored --nocapture

Very interesting thing happened where there was an improvement in job waiting time but the total completion time is worse. The test finished way quicker this time too. These were the results:
Baseline records: runs/1796453107670-18944 | Solution records: runs/1796453148599-18944
Same 1000 jobs | baseline 38.519 s | solution 40.926 s | time saved -6.25%
test tests::compare_solution_with_baseline ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 18 filtered out; finished in 79.45s

This will more than likely be a problem so I'll do some consulting to try and understand why that happened. So apparently, the cause was that CPU jobs are being heavily disadvantaged compared to the IO jobs. The waiting is very disproportionate. I'll more than likely need to consult to fix this as well. So, I changed up the pop() function once again so that it calculates how long each job has been waiting. If a job has waited at least one second and can fit within the available resources, it gets priority. Otherwise, the function falls back to the first job that fits. Its an aging process. I'll probably need another test too, so I'll go consult and see if thats true or not. I added another test to tests.rs.

I ran a cargo test --all-targets and my results were: test result: ok. 19 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.18s. So the modified pop() function is working thankfully, so now I'm going to run: cargo test --release compare_solution_with_baseline -- --ignored --nocapture

So this one actually performed worse than the previous one, so I will be reverting back to the previous pop() function. Here are the results:
Baseline records: runs/1796456012223-25668 | Solution records: runs/1796456058339-25668
Same 1000 jobs | baseline 42.721 s | solution 46.113 s | time saved -7.94%
test tests::compare_solution_with_baseline ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 19 filtered out; finished in 88.84s

Trial and error is important. I removed the test I added into tests.rs. The idea was basically to implement an aging system where jobs waiting at least one second would get priority when they could fit. This was to prevent larger jobs from waiting too long but it didn't work so I'm going to move on and continue with the previous implementation. I may have made a big deal out of nothing but that's fine. For now, I'm sticking with the first-fitting implementation because it's simpler and performed better in my previous benchmark.

After reverting back to the previous pop() implementation, I need to run another cargo test --all-targets. Here are the results:
test result: ok. 18 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.17s. Everything works thankfully.
Now, I'm going to run cargo run --release and see what I get. Here's what I got:
Completed 1000 tasks in 41.51 s
Average wait: 5758.14 ms; average turnaround: 5955.93 ms
Peak reserved slots: 8/8; peak budget: 100/100
Final reserved slots: 0; final budget: 0
all 1000 jobs done, budget ok :)
Saved 1000 task records and 379 monitor samples to runs/1796457888658-11920

It's good to see that the 1000 tasks were all completed, and that the completion time matched the 40 seconds of the baseline test. I ended up using the entire budget too which I'm pretty sure is normal or at least I hope it is.

## Step 3: Share thoughts with my friends


