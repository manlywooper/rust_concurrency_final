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

Just some additional things: I ran another test after reading one of my classmate's feedback, so the first command I did was:
cargo test --release compare_solution_with_baseline -- --ignored --nocapture
and I actually got a time that was better than the baseline, here are the results:
Baseline records: runs/1796521207893-19732 | Solution records: runs/1796521246043-19732
Same 1000 jobs | baseline 38.965 s | solution 38.147 s | time saved +2.10%
test tests::compare_solution_with_baseline ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 18 filtered out; finished in 77.12s

I ran another cargo run --release and these were the results:
Completed 1000 tasks in 40.19 s
Average wait: 6123.68 ms; average turnaround: 6314.74 ms
Peak reserved slots: 7/8; peak budget: 100/100
Final reserved slots: 0; final budget: 0
all 1000 jobs done, budget ok :)
Saved 1000 task records and 368 monitor samples to runs/1796521406623-12552

Looks like this time around one worker wasn't needed for this run which is cool to see, since it shows that the workloads really are randomly generated.

Here are two more cargo run --release outputs:
Completed 1000 tasks in 42.75 s
Average wait: 5605.51 ms; average turnaround: 5807.50 ms
Peak reserved slots: 7/8; peak budget: 100/100
Final reserved slots: 0; final budget: 0
all 1000 jobs done, budget ok :)
Saved 1000 task records and 390 monitor samples to runs/1796521751508-16852

Completed 1000 tasks in 38.67 s
Average wait: 5251.17 ms; average turnaround: 5453.67 ms
Peak reserved slots: 8/8; peak budget: 100/100
Final reserved slots: 0; final budget: 0
all 1000 jobs done, budget ok :)
Saved 1000 task records and 354 monitor samples to runs/1796521845024-8968

## Step 3: Share thoughts with my friends


Mario Torres Duran: Step 2) Engagement. I believe that to improve the time it takes to complete all the tasks, I first need to make sure that the eight worker threads can execute tasks concurrently. Since the workers share a receiver protected by a mutex, I think the problem may be related to how long the mutex remains locked. The workers should only need to lock the receiver when retrieving a task and should release it before executing the task so that other workers can retrieve their own tasks.
As for the scheduling budget, I believe that the manager should reserve both the worker slot and the required budget when dispatching a task rather than waiting until the task starts executing. This would allow the manager to keep track of the resources that have already been assigned and prevent it from dispatching more tasks than the available capacity allows. To prevent premature termination, I think the manager should take into consideration whether the producer has finished submitting tasks instead of only checking whether all currently arrived tasks have been completed. There could be periods when there are no tasks waiting or executing, but more tasks are still scheduled to arrive.
Once these problems are corrected, I want to investigate changing the FCFS scheduling policy. For example, if the available budget is 30 units and the first task in the queue requires 35 units, the current policy would prevent any other task from being dispatched. However, if there is another task in the queue that only requires 10 units, I believe allowing that task to execute instead of waiting could reduce the amount of time that workers remain idle. I am still unsure how much this approach will improve the overall completion time or how it will affect the waiting times of more expensive tasks.

Mario's feedback: Did not provide any...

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

Isai's feedback: Did not provide any...


Alan Sandoval: 
Step 0: Perplexity After forking the repo from the given link and cloning it onto my laptop I first wanted to see what the given task from the client was and what was wrong with the given program that the junior dev implemented. I made sure to read the README file and the CLIENT.md file as well. After going over those files and seeing the README complaints I started off by running the test file. The test file gave me 18 total tests, 11 passed, 6 failed, and 1 ignored. It took me a while to fully understand to fully interpret and understand the results but eventually the first thing I noticed was that jobs with a cost of 60 were still being dispatched consecuvitely even though the total available budget is only 100. The budgest also remains at 0 but im not sure yet what that means exactly. Another clear issue was that one of the tests expected three jobs to complete, but only one completed it stopped prematurely. The timestamps also show that the jobs execute one after another instead of concurrently because we have several workers. After going through the tests I need to better understand why the fails are happening. I need to see why the budget remains at zero, why the manager can dispatch jobs that exceed the available budget, why the program stops prematurely, why are the 8 workers not being used at the same time. And additionally I also have to see if first come first served is truly the most efficient outcome. Ill probably need to run some benchmark against different scheduling approaches for this.

Step 1 Comprehension: So far my current understanding of the main requirements of the program is that it should optimally handle scheduling jobs while working with a limited amount of workers and a limited budget. The client provides 1000 jobs, 8 workers, 100 budget units, IO jobs that each cost 10 units, CPU jobs that cost 35 units each and an average duration of 200ms and average interval of 20ms these are the givens. I also learned that the budget does not represent CPU usage, both IO and CPU jobs perform CPU-bound they just have different costs for scheduling. We also need to be aware that in this problem budget is really important because it directly determines how many more jobs we can dispatch meaning the amount of workers available doesnt contribute much to it. We can have several workers open but most of our budget can be used up by two CPU jobs. I can also see that the program is divided into producer, dispatch, policy, manager, workers, and monitor. The producer sends jobs over time, the dispatch policy stores the waiting jobs and determines which jobs go next, the manager checks available resources, reservers them and sends jobs to the workers the workers then execute the jobs and the monitor records the activity of the system. Also because the job can be assigned to a worker without having started executing the budget must be reserved at dispatch rather than execution this is what probably caused one of the failed test earlier because the manager could think more resources are available than there actually are. Looking through the solution.rs I was able to decide which areas Id want to start analyzing and working on initially. The scheduling policy is probably my first one. The current implementation uses a VecDeque and follows a first come first serve approach. An initial thought off the top of my head is to select jobs based on what fits within the current budget instead of strictly following arrival order but that introduced me to a new issue which can leave more expensive jobs waiting for a really long time is IO jobs keep coming in. I will need to keep brainstorming as I go for better approaches. Budget reservation is another section I want to tackle I noticed that the worker slot is reserved during dispatch but the budget is not reserved until the job starts which contradicts the client documentation and appears to explain some of the failed test too. Should_stop also allows the manager to stop if all currently arrived jobs have been completed even if the producer has not finished submitting jobs which helped me understand why an empty queue does not mean that the program is done. I realize we will have to implement a lot of previously worked tools from rust that we have used in class like mutexes Arc Condvar this is something I will likely find challenging since they're still fairly new concepts that a struggled with in class.

Step 2: Engagement

Cycle 1 - Budget Reservation

Attempt: I started with the budget reservation issue since it was an obvious problem and seemed easier to start with. For on_dispatch and on_start I decided that budget should be reserved on_dispatch alongside the worker reservation rather than waiting for the worker to actually start the job. My expectation was that this would resolve some of the failed tests that relate to the budget without necessarily fixing other issues.

Consultation: I started investigation possible implementations with AI and online resources. A key thing was that I had to make sure was that I removed the reservation from on_start as well so that the same job would not be counted twice. I also learned that the underscore in _t was an intentional unused variable. Since I needed the task parameter in on_dispatch I changed it to t and did the opposite in on_start. The engine already releases the budget when a job finishes so I did not need to modify that section

Implementation: I moved the cpu_reserved increment and the peak_cpu check into on_dispatch and left on_start responsible for incrementing the started counter. I ran the cargo test again and the results were 15 passed, 2 failed, 1 ignored compared to the previous test before any changes which consisted of 11 passed and 6 failed. The bad_policy, budget_wait, wake and cpu_budget_limits_expensive_tasks test are now passing. Some new errors did arise though like the procedure_follows_a_scheduled_arrival_time test was previously passing but now fails Id have to investigate further to identify the root cause. The budget is also properly reflected in the terminal when a job is dispatched. For now the change has resolved the budget reservation problem

Cycle 2: - Premature Shutdown

Attempt: For the second cycle I focused on fixing the premature shutdown problem. I addressed the should_stop function I noticed that the condition e && (z || d) allows the manager to stop even if the producer has not finished submitting jobs.My initial thought was to remove d from the condition altogether and only keep e && z since those are the two conditions the client actually needs.

Consulation: I learned that even though we no longer need the Counters parameters we should keep it because the function is alled from engine.rs which we are not supposed to modify, instead we can renamte it to _c.

Implementation: I removed the declaration of d and simplified the return condition to e&&z. After applying these changes I ran the test again and the results were great. Results showed that 17 passed 0 failed and 1 ignored. Meaning both of the previously failed test are no passing as well. All the tests are passing now but the program still has several short comings which shows that the current tests are not sufficient to properly test the full scope of what the client needs. For example we still need to address the issue of workers executing jobs sequentially. I will likely have to implement new tests to properly ensure all requirements are being met

Cycle 3 - Worker Concurrency

Attempt: We know that all 17 active tests are passing but I still see several issues with the program. One of them being jobs executing sequentially despite having eight workers. My plan is to submit eight IO jobs simultaneously and examine whether their execution times overlap. Each job costs 10 budget units meaning all eight jobs should fit within our constraints of 8/8 workers required and 80/100 budget

Consulation

I was thinking I can test whether the program finishes within a certain number of milliseconds, but that would not be reliable because different computers have different performance capabilities. Knowing that I think checking the actual start and finish timestamps of each job is the way to go. If one job starts before another finishes, their executions times overlap. This provides stronger evidence of concurrent execution without relying on an arbitrary performance threshold.

Implementation:

I added a new test called workers_execute_jobs_concurrently to test.rs I used nested loops to compare the start and finish times of every unique pair of jobs and check if their execution times overlap. After running the tests I got the following results: 17 passed 1 failed and 1 ignored. The new implemented test was the only one that failed which is what I was already expecting. This shows that worker 7 executed all eight jobs by itself. The first job started at 16ms and the last job finished at 176ms, even though all eight worker slots and 80 budget units were reserved only one worker was actually executing jobs. This also confirmed that the original tests were not sufficient to verify all of the clients requirements.

Attempt:

Now that I confirmed my initial thoughts of the problem by creating the new tests I went back to the solution.rs file to attempt and solve the run_worker issues. I believe the issue is that mutex is preventing the other workers from receiving jobs while one worker is executing a job.

Consultation:

I learned that because the receiver is locked inside the while let condition, the mutex guard remains alive throughout the whole loop body. This means that the mutex is still locked even while the job is executing. Removing the mutex entirely will introduce other problems since the workers shre the same received I instead just want to limit the scope of the mutex so that it is released immediatley after receiving a job. This should allow the other workers to receive their own jobs while the first worker is still executing.

Implementation:

What I ended up doing was replacing the while let with a regular loop and creating a separate scope where the worker receives the job this way the mutex gets released once the job is received instead of holding onto it throughout the entire execution of the job. Everything else in the function stayed the same. I ran my individual test again and this time it passed going through the terminal output I could actually see all 8 workers being used and jobs were starting before other jobs had finished. Previously worker 7 was doing all the work and the last job finished at 176ms compared to now where the last job finished at 49ms which is roughly a 72% improvement in completion time. Of course this is only one run and Id probably need to run more tests to get a more accurate comparison. I then ran all the tests again and got 18 passed, 0 failed and 1 ignored with an execution time of 0.33 seconds so nothing from my previous changes appears to have been affected. This proved why additional tests were needed since all the original tests were passing despite the program still having issues. I also didnt realize how much the scope of a mutex could affect performance until I tested it myself.

Cycle 4 - Improving the Scheduling Policy

Attempt:

In this cycle I focused on improving the scheduling, before anything I ran the benchmark provided by the client to see how my current solutions performs against the baseline. Since both are still using FCFS I expected the results to be fairly similar.

Baseline: 39.129s Solution: 39.039s Time saved: 0.23%

The output showed that several instances where there were available workers and some available budget but the manager was still waiting because the next job in the queue was too expensive. This ties back directly to my initial idea from step 1 of selecting jobs based on what fits in the available budget instead of strictly following arrival order

Consultation:

I learned that this is essentially a First Fit approach where instead of only checking the first job we iterate through the queue until we find one that fits. One downside is that we now have a worst case time complexity of O(n) instead of O(1) when selecting a job. Another concern that was raised is that expensvie jobs potentially being left behind.

Implementation:

I changed the pop function to iterate through the queue and return the first job that fits within the available resources. I kept the same VecDeque and didnt change anything else. All active tetst passed so I proceeded to run the benchmark again. Results were:

Baseline: 40.087s Solution: 39.001s Time saved: 2.71%

The improvement was not as big as I was expeting but I still managed to save a little over a second. Towards the end of the output I noticed that most of the remaining jobs being dispateched were CPU jobs. There were several instances where 6 workers were available and 30 budget units were still available but not other job could fit it. This might be because allowing cheaper jobs to get ahead we are leaving too many expensive jobs towards the end of the workload and hurting overall performance. Ill have to try to experiment with another approach that takes this into consideration if see if that yields better results.

Cycle 5 - Best Fit Scheduling

Attempt:

With this approach I wanted to try and see what would happend if I prioritized the more expensive jobs indtead. I wanted to do this because what if I could get more CPU jobs out of the way earlier so that I could avoid a bunch of them left towards the end where only two workers can be used at a time.

Consultation:

I decided to try a Best Fit approach where instead of returning the first job that fits I go through the queue and select the most expensive job that fits within the available budget. I can still dispatch IO josb when CPU jobs dont fit. One concern with this approach is that I could now be delaying IO jobs instead but I wanted to see what the results would look like

Implementation:

I modified the pop functoin again and added a variable called best which keeps track of the index of the most expensive job that fits. If another job with a higher cost is found I just update the best once I finish going through the queue I removed and return that job.

Benchmark results: 40.376s Solution: 37.375s Time saved: 7.43%

The improvement was bigger than the previous attempt. Going through the output I also noticed that at the end of the workload most of the remaining jobs were IO jobs and all 8 workers were being used at several points instead of just two like in the previous improvement. Im also wondering if taking the duration of the time into consideration could improve the scheduling further since task 995 had a duration of 1459ms and was the last job to finish. But I think I'll stick with this approach since it gave me a decent improvement. A limitation of my benchmark is that each comparison generates a different workload. The baseline and solution run the same jobs within each comparison but I still cant guarantee that the Best Fit will always outperform First Fit.

Alan's feedback to me: I thought your aging approach was pretty interesting cause I also noticed how CPU jobs were being left behind with First Fit. Id suggest trying to prioritize the most expensive job that fits within the budget since that gave me better results. Maybe also run the benchmark a couple more times since the workloads are randomly generated.


## Step 4: Reflection

Step 4: Reflection. Honestly, I still don't fully understand the implementation of the code, especially some of the Rust-specific stuff involving threads, Mutex, Arc, and how everything just communicates with each other. However, I do think I understand the overall idea of the assignment much better now. I understand that there are jobs that need to be completed while working within certain resource limits, specifically the 8 workers and the 100 budget points. The goal is to schedule these jobs in a way that completes them as efficiently as possible without exceeding those limits, so a fairly straightforward assignment. The main parts I was confused about actually were after running the big cargo command. After implementing the first-fitting approach it showed that it helped with job waiting times but the overall completion time was worse than the initial baseline test, so I figured I had to fix it somehow. So I tried the aging system to try and fix the waiting problem but that performed worse so I reverted back to the first-fitting approach. Overall, I'm definitely no expert in coding with Rust but I do feel like I understand the problem, and the reasoning behind the changes I made. I also learned its important to test different approaches and not just to stick to one, as it can really open your eyes to what's happening.