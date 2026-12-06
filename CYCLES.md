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


Mario Torres Duran: Step 2) Engagement. I believe that to improve the time it takes to complete all the tasks, I first need to make sure that the eight worker threads can execute tasks concurrently. Since the workers share a receiver protected by a mutex, I think the problem may be related to how long the mutex remains locked. The workers should only need to lock the receiver when retrieving a task and should release it before executing the task so that other workers can retrieve their own tasks.
As for the scheduling budget, I believe that the manager should reserve both the worker slot and the required budget when dispatching a task rather than waiting until the task starts executing. This would allow the manager to keep track of the resources that have already been assigned and prevent it from dispatching more tasks than the available capacity allows. To prevent premature termination, I think the manager should take into consideration whether the producer has finished submitting tasks instead of only checking whether all currently arrived tasks have been completed. There could be periods when there are no tasks waiting or executing, but more tasks are still scheduled to arrive.
Once these problems are corrected, I want to investigate changing the FCFS scheduling policy. For example, if the available budget is 30 units and the first task in the queue requires 35 units, the current policy would prevent any other task from being dispatched. However, if there is another task in the queue that only requires 10 units, I believe allowing that task to execute instead of waiting could reduce the amount of time that workers remain idle. I am still unsure how much this approach will improve the overall completion time or how it will affect the waiting times of more expensive tasks.

Isai Quirino: Step 1, Comprehension:
This time around, I carefully looked into the CLIENT.md and I believe the objective is to provide the dispatch policy that decides which pending job should run next. Every job requires one worker and part of a shared budget. The task manager is in charge of sending the the job that fits decided by the policy to a worker. The manager also keeps the pending jobs in the dispatch policy.
For every run, there are 1000 jobs of types: Io and Cpu. The first type make up about 70% and 10 units. The second make up 30% and cost 35 units. With 8 workers, the dispatch policy should be able to choose the right job for the next available worker on a budget of 100 units. It is important to note that here the budget units are a scheduling limit not a measurement of CPU usuage.
It took me a while to understand the Baseline implementation but if I understood it correctly, that implementation waits until there is enough budget units to dispatch the oldest waiting job, the same that first arrived before others that have not been popped yet. For example, say I already have seven workers currently working on a task each of type 1. One worker is left to be able to receive a stored job in the dispatch policy. However, with this implementation, because the job costs 35 units for example and there is only 30 free budget units, the worker can not take this job until another worker has finished its job, returning the units it used to complete the job. One can see the limitations of doing it this way which leaves the problem of how it can be improved. This I believe, is the goal.
The README also reports three complaints: it seems like only one worker is running, the budget goes over 100 when many jobs arrive, and jobs stop running after a quiet pause. These matter because CLIENT.md guarantees that workers run in parallel, reserved budget never exceeds 100, and the manager keeps running through quiet periods.
Step 2, Engagement:

The Problem:
To recap, the problem is that the Baseline implementation does not always send a job that could use an available worker. It can get stuck when there are not enough budget units to give the front task to the next available worker, even though pending jobs behind it may fit within the available budget.

The necessary change:
Instead of pop returning None when this happens, it should return another job that fits in free. If this is done, however, a Cpu task may be continuously skipped over while Io tasks keep using the budget. An idea is that if, at the moment pop is called, there are enough units and an available worker to complete a Cpu task, then that task is sent to a worker by the manager. If not, the policy checks whether there is enough budget for an Io task.

Bug fixes:
There are also three bugs in solution.rs. First, run_worker holds the receiver lock while a job runs, so the other workers must wait. I would release the lock after receiving the job and before running it. Second, budget is not reserved until a job starts, so the manager can dispatch jobs against the same free units. I would reserve the budget in on_dispatch instead of on_start. Third, should_stop can end the run during a quiet pause. I would stop only when no job is waiting and the producer is done.

Expectations:
If the policy is changed as proposed and applied to the previous example, the one available worker could take an Io task, using 10 of the 30 available units. This gets another task running from the larger share of the workload instead of leaving the worker idle. Because each run has 1,000 jobs, the approximate total budget costs for Io and Cpu tasks are 7,000 and 10,500 units respectively. Even though Io tasks cost less overall, stalling them would hurt in the long run since they make up 70% of the workload.

Downsides?
If Cpu jobs keep arriving, an older Io job could be passed over repeatedly because Cpu jobs have priority. It may only run when there is leftover room that a Cpu job can't use. To limit this, if an Io job has been waiting more than 1 second, it is sent before any Cpu job. If it doesn't fit yet, nothing else is sent until it does. The tradeoff is that some budget or workers may briefly sit idle.

Testing:
Cpu priority: add an Io job followed by a Cpu job, with 100 units free and neither waiting more than 1 second. pop should return the Cpu job.
Filling gaps: use the same jobs with only 30 units free. pop should return the Io job.
Waiting limit: call pop after the Io job has waited more than 1 second, with 100 units free. It should return the Io job first.
No free workers: with zero free worker slots, pop should return None.
I would then run cargo test --all-targets and the comparison against Baseline several times, since each workload is random. I would compare total completion time, average wait, and the longest wait for each job type, while checking that the budget never exceeds 100 and all 1,000 jobs finish. To check the bug fixes, I would confirm that several jobs run at the same time, that many Cpu jobs arriving at once never push the budget over 100, and that a job arriving after a long pause still finishes.




## Step 4: Reflection

Step 4: Reflection. 