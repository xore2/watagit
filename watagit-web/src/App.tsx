// src/App.tsx (or wherever your RepoView lives)
import { useEffect, useState } from 'react';
import { useParams, Link } from 'react-router-dom';
import { FileText, GitCommit, Clock, User, AlertCircle } from 'lucide-react';

interface CommitEntry { hash: string; author: string; time: number; message: string; diff: string; }
interface FileEntry { path: string; content: string; }
interface RepoData { info: any; tree: FileEntry[]; commits: CommitEntry[]; }

export default function RepoView() {
  const { name } = useParams();
  const [data, setData] = useState<RepoData | null>(null);
  const [error, setError] = useState<string>('');
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    if (!name) return;
    
    setLoading(true);
    setError('');
    
    fetch(`/api/${name}.json`) 
      .then(res => {
        if (!res.ok) throw new Error(`HTTP ${res.status}: ${res.statusText}`);
        return res.json();
      })
      .then(d => {
        console.log("Loaded Data:", d); // Debug check
        setData(d);
        setLoading(false);
      })
      .catch(err => {
        console.error("Fetch Error:", err);
        setError(err.message);
        setLoading(false);
      });
  }, [name]);

  
  if (loading) return <div className="p-8 text-gray-500 animate-pulse">Loading repository...</div>;
  
  if (error) return (
    <div className="min-h-screen bg-white p-8 flex items-center justify-center">
      <div className="text-red-500 flex items-center gap-2 border border-red-200 p-4 rounded bg-red-50">
        <AlertCircle size={20} />
        <span>Error: {error}</span>
        <Link to="/" className="ml-4 underline text-blue-600">Go Back</Link>
      </div>
    </div>
  );

  if (!data) return <div className="p-8">No data found.</div>;

  return (
    <div className="min-h-screen bg-white text-gray-900 font-sans p-6 max-w-5xl mx-auto">
      
      <header className="border-b pb-4 mb-6 flex items-center justify-between">
        <div className="flex items-center gap-4">
          <Link to="/" className="text-sm text-blue-600 hover:underline">← All Repos</Link>
          <h1 className="text-xl font-bold">{data.info.name}</h1>
        </div>
        <span className="text-sm text-gray-500 bg-gray-100 px-2 py-1 rounded">
          {data.info.branch} • {new Date(data.info.time * 1000).toLocaleDateString()}
        </span>
      </header>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        
        <aside className="md:col-span-1 border-r pr-4">
          <h2 className="font-semibold mb-3 flex items-center gap-2">
            <FileText size={16} /> Files ({data.tree.length})
          </h2>
          <ul className="space-y-1 text-sm">
            {data.tree.map(f => (
              <li key={f.path} className="truncate hover:bg-gray-50 p-1 rounded cursor-pointer group relative">
                {f.path}
                {/* Hover Preview */}
                <div className="hidden group-hover:block absolute left-full top-0 ml-2 z-10 w-64 bg-black text-white text-xs p-2 rounded shadow-lg whitespace-pre-wrap break-all max-h-40 overflow-hidden">
                  {f.content.slice(0, 300)}{f.content.length > 300 ? '...' : ''}
                </div>
              </li>
            ))}
          </ul>
        </aside>

        <main className="md:col-span-2 space-y-4">
          <h2 className="font-semibold mb-3 flex items-center gap-2">
            <GitCommit size={16} /> Recent Commits ({data.commits.length})
          </h2>
          
          {data.commits.map(c => (
            <article key={c.hash} className="border rounded p-4 hover:border-blue-300 transition-colors">
              <div className="flex justify-between items-start mb-2">
                <h3 className="font-medium">{c.message}</h3>
                <code className="text-xs bg-gray-100 px-1.5 py-0.5 rounded text-gray-600">
                  {c.hash.substring(0, 7)}
                </code>
              </div>
              
              <div className="flex items-center gap-4 text-xs text-gray-500 mb-3">
                <span className="flex items-center gap-1"><User size={12}/> {c.author.split('<')[0].trim()}</span>
                <span className="flex items-center gap-1"><Clock size={12}/> {new Date(c.time * 1000).toLocaleString()}</span>
              </div>

              <details className="group">
                <summary className="cursor-pointer text-sm text-blue-600 select-none list-none flex items-center gap-1">
                  <span className="group-open:hidden">Show Diff</span>
                  <span className="hidden group-open:inline">Hide Diff</span>
                </summary>
                
                <pre className="mt-3 p-3 bg-gray-900 text-gray-100 text-xs overflow-x-auto rounded leading-relaxed">
                  <code dangerouslySetInnerHTML={{ 
                    __html: c.diff.split('\n').map(line => {
                      let cls = 'text-gray-300';
                      if (line.startsWith('+')) cls = 'text-green-400';
                      else if (line.startsWith('-')) cls = 'text-red-400';
                      else if (line.startsWith('@@')) cls = 'text-blue-400';
                      
                      const safe = line.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;');
                      return `<span class="${cls}">${safe}</span>`;
                    }).join('\n')
                  }} />
                </pre>
              </details>
            </article>
          ))}
        </main>
      </div>
    </div>
  );
}